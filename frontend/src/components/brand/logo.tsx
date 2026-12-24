import Image from "next/image";
import { cn } from "@/lib/cn";

/** Official Duoslav project mark. */
export function LogoMark({ className }: { className?: string }) {
  return (
    <Image
      src="/brand/duoslav-symbol.svg"
      alt=""
      width={36}
      height={34}
      className={cn("size-9 object-contain", className)}
      unoptimized
    />
  );
}

export function Wordmark({ className }: { className?: string }) {
  return (
    <span className={cn("inline-flex items-center gap-2 text-2xl font-black tracking-tight text-ink", className)}>
      <LogoMark />
      <span>Duoslav</span>
    </span>
  );
}
