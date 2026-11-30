import type { ReactNode } from "react";

export type StatusTone = "neutral" | "progress" | "success" | "error";

interface StatusChipProps {
  tone?: StatusTone;
  children: ReactNode;
}

export function StatusChip({ tone = "neutral", children }: StatusChipProps) {
  return (
    <span className={`chip chip--${tone}`} data-tone={tone}>
      {children}
    </span>
  );
}
