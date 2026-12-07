//! CredentialStore 與 connection registry 的契約測試（design 決策 2「credential
//! 唯一落點 OS Keychain，Rust 側進出」、決策 4「connection registry 檔案形狀與
//! 位置」；規格「connection registry 不含 secret 且跨重啟保留」）。
//!
//! CI 無 headless Keychain 可用——trait 注入是唯一可測形狀：此處測 in-memory
//! 實作的逐 origin＋種類語意；keyring 生產實作走同一 trait，於手動驗收
//! （security find-generic-password）確認。registry 檔的序列化欄位全集在此
//! 釘死：無任何 token 欄位是規格鐵律。

use speclink_desktop_lib::connections::{
    add_connection, logged_in, read_registry, remove_connection, upsert_connection, write_registry,
    ConnectionEntry,
};
use speclink_remote::credentials::{CredentialKind, CredentialStore, MemoryCredentialStore};

// --- CredentialStore：逐 origin＋種類（refresh/pat）語意 ---

#[test]
fn credentials_are_keyed_by_origin_and_kind() {
    let store = MemoryCredentialStore::new();
    store
        .set("http://a.example:8080", CredentialKind::Refresh, "spk_rt_a")
        .expect("set");

    // 同 origin 不同種類、不同 origin 同種類，互不可見。
    assert_eq!(
        store
            .get("http://a.example:8080", CredentialKind::Refresh)
            .expect("get")
            .as_deref(),
        Some("spk_rt_a")
    );
    assert_eq!(
        store
            .get("http://a.example:8080", CredentialKind::Pat)
            .expect("get"),
        None
    );
    assert_eq!(
        store
            .get("http://b.example:8080", CredentialKind::Refresh)
            .expect("get"),
        None
    );
}

#[test]
fn set_overwrites_the_previous_secret_for_the_same_slot() {
    let store = MemoryCredentialStore::new();
    store
        .set("http://a.example", CredentialKind::Refresh, "spk_rt_old")
        .expect("set");
    store
        .set("http://a.example", CredentialKind::Refresh, "spk_rt_new")
        .expect("overwrite");
    assert_eq!(
        store
            .get("http://a.example", CredentialKind::Refresh)
            .expect("get")
            .as_deref(),
        Some("spk_rt_new"),
        "rotation 回寫後最新 refresh credential 生效"
    );
}

#[test]
fn delete_removes_the_slot_and_is_idempotent() {
    let store = MemoryCredentialStore::new();
    store
        .set("http://a.example", CredentialKind::Pat, "spk_pat_x")
        .expect("set");
    store
        .delete("http://a.example", CredentialKind::Pat)
        .expect("delete");
    assert_eq!(
        store
            .get("http://a.example", CredentialKind::Pat)
            .expect("get"),
        None
    );
    // 登出時 Keychain 已空不該是錯誤——刪除不存在的 entry 冪等成功。
    store
        .delete("http://a.example", CredentialKind::Pat)
        .expect("double delete is idempotent");
}

// --- registry：序列化欄位全集，無任何 token 欄位 ---

#[test]
fn registry_round_trips_and_serializes_exactly_the_secret_free_field_set() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("connections.json");

    let entries = vec![
        ConnectionEntry {
            id: "conn_a".to_string(),
            origin: "http://a.example:8080".to_string(),
            name: "工作站 A".to_string(),
            last_actor_display: Some("Dev <dev@example.com>".to_string()),
        },
        ConnectionEntry {
            id: "conn_b".to_string(),
            origin: "http://b.example:8080".to_string(),
            name: "工作站 B".to_string(),
            last_actor_display: None,
        },
    ];
    write_registry(&path, &entries).expect("write");
    let back = read_registry(&path);
    assert_eq!(back, entries, "registry 跨重啟保留（往返不變）");

    // 欄位全集釘死：id、origin、name、lastActorDisplay——沒有其他欄位，
    // 特別是沒有任何 token/credential 欄位。
    let json: serde_json::Value = serde_json::to_value(&entries[0]).expect("serialize an entry");
    let keys: Vec<&str> = json
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["id", "lastActorDisplay", "name", "origin"],
        "欄位全集（依序排序後）：{json}"
    );

    // 身分未知時該欄位整個省略，而不是落 null。
    let bare: serde_json::Value = serde_json::to_value(&entries[1]).expect("serialize");
    let bare_keys: Vec<&str> = bare
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(bare_keys, ["id", "name", "origin"]);

    // 檔案內容整體掃一遍：不含任何 secret 樣式字面。
    let raw = std::fs::read_to_string(&path).expect("read raw");
    for needle in ["token", "secret", "spk_rt_", "spk_at_", "spk_pat_"] {
        assert!(!raw.contains(needle), "registry 檔不含 {needle}：{raw}");
    }
}

#[test]
fn upserting_the_same_origin_updates_the_display_name_in_place() {
    let mut entries = Vec::new();
    let first = upsert_connection(&mut entries, "http://localhost:8080/", "本地").expect("add");
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].origin, "http://localhost:8080",
        "baseUrl 正規化為 origin（去尾斜線/路徑）"
    );
    assert!(!entries[0].id.is_empty(), "條目有識別 id");

    // 同一位址（即使寫法不同）重複新增＝更新顯示名，不長第二條，id 穩定。
    let second = upsert_connection(&mut entries, "HTTP://LOCALHOST:8080//", "改名").expect("upsert");
    assert_eq!(entries.len(), 1, "一 origin 一條目");
    assert_eq!(entries[0].name, "改名");
    assert_eq!(first, second, "更新顯示名不換 id");

    // 不同 origin 才新增第二條。
    upsert_connection(&mut entries, "http://other.example:9000", "另一台").expect("add other");
    assert_eq!(entries.len(), 2);
}

// --- 路徑前綴底下的 server（規格「connection registry 不含 secret 且跨重啟保留」
// 新增的四個情境） ---

/// 情境「帶路徑前綴的位址保留前綴」：主機轉小寫、結尾斜線去掉、前綴留著。
#[test]
fn an_address_with_a_path_prefix_keeps_the_prefix() {
    let mut entries = Vec::new();
    upsert_connection(&mut entries, "https://Host.Example.com/team/", "團隊").expect("add");
    assert_eq!(entries[0].origin, "https://host.example.com/team");
}

/// 情境「同主機的兩個前綴是兩筆連線」：各有自己的條目與登入狀態。
#[test]
fn two_prefixes_on_one_host_are_two_connections_with_their_own_login() {
    let mut entries = Vec::new();
    let team = upsert_connection(&mut entries, "https://host.example.com/team", "團隊").expect("add team");
    let other = upsert_connection(&mut entries, "https://host.example.com/other", "另一個").expect("add other");
    assert_ne!(team, other);
    assert_eq!(
        entries.iter().map(|e| e.origin.as_str()).collect::<Vec<_>>(),
        ["https://host.example.com/team", "https://host.example.com/other"]
    );

    let store = MemoryCredentialStore::new();
    store.set(&entries[0].origin, CredentialKind::Refresh, "spk_rt_team").expect("set");
    assert!(logged_in(&entries[0].origin, &store), "登入的那一個顯示已登入");
    assert!(!logged_in(&entries[1].origin, &store), "另一個前綴仍是未登入");
}

/// 情境「貼上專案網址只留伺服器根」：和直接填伺服器位址是同一筆連線。
#[test]
fn a_pasted_project_url_keeps_only_the_server_root() {
    let mut entries = Vec::new();
    let pasted = upsert_connection(
        &mut entries,
        "https://host.example.com/team/api/speclink/v1/projects/acme",
        "貼上的",
    )
    .expect("add");
    assert_eq!(entries[0].origin, "https://host.example.com/team");

    let typed = upsert_connection(&mut entries, "https://host.example.com/team", "手填的").expect("upsert");
    assert_eq!(pasted, typed, "同一個伺服器根不長第二條");
    assert_eq!(entries.len(), 1);
}

/// 情境「帶查詢的位址被拒絕」：新增卡顯示的就是這一句，清單檔不變。
#[test]
fn an_address_with_a_query_or_a_fragment_is_refused_with_the_reason() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("connections.json");

    for address in ["https://host.example.com/team?x=1", "https://host.example.com/team#top"] {
        let err = add_connection(&path, address, "壞").expect_err("帶查詢或片段的位址被拒");
        assert_eq!(err, "伺服器位址不能帶查詢或片段（? 或 #）", "{address}");
    }
    // `..` 會被 HTTP 用戶端解掉，請求會落在這個位址以外：同樣拒絕。
    let err = add_connection(&path, "https://host.example.com/team/../other", "壞").expect_err("含 .. 的位址被拒");
    assert_eq!(err, "伺服器位址的路徑不能含 . 或 .. 區段、反斜線或控制字元");
    assert!(!path.exists(), "被拒的新增不寫清單檔");
}

#[test]
fn an_invalid_base_url_is_refused() {
    let mut entries = Vec::new();
    upsert_connection(&mut entries, "not-a-url", "壞").expect_err("無 scheme 的輸入被拒");
    assert!(entries.is_empty());
}

#[test]
fn concurrent_adds_serialize_and_lose_no_entries() {
    // async 化後 connection_add 不再由主執行緒天然序列化：無鎖的
    // read→upsert→write 併行時會互相蓋寫。add_connection 的行程內鎖必須
    // 讓每一筆都留下來。
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("connections.json");
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let path = path.clone();
            std::thread::spawn(move || {
                add_connection(&path, &format!("http://host{i}.example:8080"), &format!("c{i}"))
                    .expect("add")
            })
        })
        .collect();
    for h in handles {
        h.join().expect("add thread");
    }
    assert_eq!(
        read_registry(&path).len(),
        8,
        "併行 add 一筆都不得丟失"
    );
}

#[test]
fn remove_connection_deletes_the_entry_and_is_idempotent() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("connections.json");
    let entry = add_connection(&path, "http://gone.example:8080", "要移除").expect("add");
    let credentials = MemoryCredentialStore::new();

    let removed = remove_connection(&path, &entry.id, &credentials).expect("remove");
    assert_eq!(removed.as_deref(), Some("http://gone.example:8080"));
    assert!(read_registry(&path).is_empty(), "條目已刪");

    // 冪等：不存在的 id 是 no-op。
    let missing = remove_connection(&path, &entry.id, &credentials).expect("idempotent");
    assert_eq!(missing, None);
}

#[test]
fn a_corrupt_registry_file_reads_as_an_empty_list() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("connections.json");
    std::fs::write(&path, "{{{ not json").expect("write corrupt bytes");
    assert!(read_registry(&path).is_empty(), "壞 JSON 歸零清單、不崩潰");
    // 檔案不存在同樣是空清單。
    assert!(read_registry(&dir.path().join("missing.json")).is_empty());
}
