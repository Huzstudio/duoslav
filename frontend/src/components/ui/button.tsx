import { cva, type VariantProps } from "class-variance-authority";
import Link from "next/link";
import { forwardRef, type ButtonHTMLAttributes, type ComponentProps } from "react";
import { cn } from "@/lib/cn";
import { Spinner } from "./spinner";

// Solid buttons turn neutral when disabled so the state does not depend on faded colour alone.
const solidDisabled = "disabled:bg-surface-sunken disabled:text-ink-subtle disabled:shadow-none disabled:opacity-100";

export const buttonStyles = cva(
  "relative inline-flex select-none items-center justify-center gap-2 rounded-control font-bold tracking-wide transition-[transform,box-shadow,background-color] duration-100 disabled:cursor-not-allowed disabled:opacity-50 aria-disabled:cursor-not-allowed aria-disabled:opacity-50 active:enabled:translate-y-[2px] active:enabled:shadow-none",
  {
    variants: {
      variant: {
        primary: `bg-brand text-ink-inverse shadow-press-brand hover:enabled:brightness-105 dark:text-[#1a0d06] ${solidDisabled}`,
        secondary: "border-2 border-line bg-surface text-ink shadow-press hover:enabled:bg-surface-muted",
        ghost: "text-ink-muted hover:enabled:bg-surface-muted hover:enabled:text-ink",
        link: "h-auto px-0 font-semibold text-brand-strong underline-offset-4 hover:underline dark:text-brand-ink",
        success: `bg-success text-ink-inverse shadow-[0_4px_0_var(--success-ink)] dark:text-[#04140c] ${solidDisabled}`,
        danger: `bg-danger text-ink-inverse shadow-[0_4px_0_var(--danger-ink)] dark:text-[#1f070b] ${solidDisabled}`,
        inverse: "bg-ink text-ink-inverse hover:enabled:opacity-90",
      },
      size: {
        sm: "h-9 px-3 text-sm",
        md: "h-12 px-5 text-base",
        lg: "h-14 px-6 text-base sm:text-lg",
        icon: "size-11 p-0",
      },
      block: { true: "w-full" },
    },
    compoundVariants: [{ variant: "link", class: "h-auto px-0" }],
    defaultVariants: { variant: "primary", size: "md" },
  },
);

type StyleProps = VariantProps<typeof buttonStyles>;
export type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & StyleProps & { loading?: boolean };

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(function Button(
  { className, variant, size, block, loading, disabled, children, type = "button", ...props },
  ref,
) {
  return (
    <button
      ref={ref}
      type={type}
      className={cn(buttonStyles({ variant, size, block }), className)}
      disabled={disabled || loading}
      aria-busy={loading || undefined}
      {...props}
    >
      {loading && <Spinner className="size-5" />}
      {children}
    </button>
  );
});

export function ButtonLink({ className, variant, size, block, ...props }: ComponentProps<typeof Link> & StyleProps) {
  return <Link className={cn(buttonStyles({ variant, size, block }), className)} {...props} />;
}
