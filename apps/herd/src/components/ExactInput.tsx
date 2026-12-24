import { useId, type ComponentProps } from "react";
import { Input } from "@speclink/ui";

interface ExactInputProps extends Omit<ComponentProps<typeof Input>, "onChange"> {
  /** 不能用的原因，寫在底下；沒有時是 null。 */
  problem: string | null;
  onChange: (value: string) => void;
}

/** 名稱與指令的輸入框：照使用者打的，不自動改字；不能用的原因寫在底下。 */
export function ExactInput({ problem, onChange, ...props }: ExactInputProps) {
  const id = useId();
  return (
    <>
      <Input
        autoComplete="off"
        autoCapitalize="off"
        autoCorrect="off"
        spellCheck={false}
        aria-invalid={problem !== null || undefined}
        aria-describedby={problem === null ? undefined : id}
        onChange={({ target }) => onChange(target.value)}
        {...props}
      />
      {problem !== null && (
        <p id={id} role="alert" className="mt-1 text-xs text-destructive">
          {problem}
        </p>
      )}
    </>
  );
}
