import { BookOpen, BookText, Flag, Headphones, LibraryBig, MessagesSquare, RotateCcw, Target, Trophy } from "lucide-react";
import type { UnitKind } from "@/lib/api";

export const kindIcon: Record<UnitKind, typeof BookText> = {
  grammar: BookText,
  vocab: LibraryBig,
  real: MessagesSquare,
  skills: Headphones,
  checkpoint: Flag,
  test: Trophy,
  placement: Target,
  review: RotateCcw,
};

export const isAssessmentKind = (k: UnitKind | null) => k === "checkpoint" || k === "test";

/** The contract does not classify lessons yet; unknown kinds get a neutral lesson icon. */
export const iconFor = (k: UnitKind | null) => (k ? kindIcon[k] : BookOpen);

export function KindIcon({ kind, className }: { kind: UnitKind | null; className?: string }) {
  const Icon = kind ? kindIcon[kind] : BookOpen;
  return <Icon className={className} aria-hidden />;
}
