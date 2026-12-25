// jsdom 沒有版面，拖不動：攔下拖曳套件收到的回呼，直接說「拖到哪裡放開」。測試檔開頭要寫：
// vi.mock("@dnd-kit/core", async (original) => (await import("./fakeDrag")).withFakeDrag(await original()));
import { act } from "@testing-library/react";

type DndKit = typeof import("@dnd-kit/core");
type Id = string | number;

/** 最後畫出來的那一處拖曳收到的回呼。 */
let latest: Record<string, (event: unknown) => void> = {};

export const withFakeDrag = (actual: DndKit): DndKit => {
  const DndContext = (props: Parameters<DndKit["DndContext"]>[0]) => {
    latest = props as never;
    return <actual.DndContext {...props} />;
  };
  return { ...actual, DndContext: DndContext as DndKit["DndContext"] };
};

export const pickUp = (id: Id) => act(() => latest.onDragStart({ active: { id } }));
export const drop = (id: Id, over: Id) => act(() => latest.onDragEnd({ active: { id }, over: { id: over } }));
