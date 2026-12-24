"use client";

import Link from "next/link";
import type { ReactNode } from "react";
import { Wordmark } from "@/components/brand/logo";
import { LocaleSwitch } from "@/components/shell/locale-switch";

export function AuthLayout({
  title,
  subtitle,
  children,
  footer,
  icon,
}: {
  title: string;
  subtitle?: ReactNode;
  children?: ReactNode;
  footer?: ReactNode;
  icon?: ReactNode;
}) {
  return (
    <div className="flex min-h-dvh flex-col">
      <header className="flex items-center justify-between px-4 py-4 sm:px-8">
        <Link href="/" aria-label="Duoslav">
          <Wordmark className="text-xl" />
        </Link>
        <LocaleSwitch />
      </header>
      <main id="main" className="flex flex-1 items-start justify-center px-4 pt-6 pb-12 sm:items-center sm:pt-0">
        <div className="w-full max-w-[24rem] animate-rise">
          <div className="mb-8 flex flex-col items-center text-center">
            {icon && <div className="mb-4 flex size-16 items-center justify-center rounded-full bg-brand-soft text-brand [&_svg]:size-8">{icon}</div>}
            <h1 className="text-3xl leading-tight font-extrabold tracking-tight text-balance">{title}</h1>
            {subtitle && <p className="mt-2 text-ink-muted text-pretty">{subtitle}</p>}
          </div>
          {children}
          {footer && <div className="mt-8 text-center text-sm text-ink-muted">{footer}</div>}
        </div>
      </main>
    </div>
  );
}
