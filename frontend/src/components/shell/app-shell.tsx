"use client";

import { BookOpen, Headphones, ClipboardCheck, Home, LibraryBig, LineChart, LogOut, RotateCcw, Settings, Shield, User } from "lucide-react";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import type { ReactNode } from "react";
import { LogoMark, Wordmark } from "@/components/brand/logo";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";
import { useSession } from "@/providers/session";

type Item = { href: string; label: string; icon: typeof Home; mobile?: boolean };

export function AppShell({ children }: { children: ReactNode }) {
  const { m, locale } = useI18n();
  const { user, signOut } = useSession();
  const path = usePathname();
  const router = useRouter();
  const staff = user?.roles.some((r) => r === "editor" || r === "admin");
  const items: Item[] = [
    { href: "/home", label: m.nav.home, icon: Home, mobile: true },
    { href: "/listening", label: locale === "ru" ? "Аудирование" : "Dinleme", icon: Headphones, mobile: true },
    { href: "/learn", label: m.nav.learn, icon: BookOpen, mobile: true },
    { href: "/review", label: m.nav.review, icon: RotateCcw, mobile: true },
    { href: "/vocabulary", label: m.nav.vocabulary, icon: LibraryBig, mobile: true },
    { href: "/dialogues", label: locale === "ru" ? "Диалоги" : "Diyaloglar", icon: BookOpen },
    { href: "/verbs", label: locale === "ru" ? "Неправильные глаголы" : "Düzensiz fiiller", icon: LibraryBig },
    { href: "/offline", label: locale === "ru" ? "Скачанные уроки" : "İndirilen dersler", icon: BookOpen },
    { href: "/tests", label: m.nav.tests, icon: ClipboardCheck },
    { href: "/progress", label: m.nav.progress, icon: LineChart },
    { href: "/profile", label: m.nav.profile, icon: User },
    { href: "/settings", label: m.nav.settings, icon: Settings },
    ...(staff ? [{ href: "/admin", label: m.nav.admin, icon: Shield }] : []),
  ];
  const active = (href: string) => path === href || path.startsWith(`${href}/`);
  const onSignOut = async () => {
    await signOut();
    router.replace("/login");
  };

  return (
    <div className="min-h-dvh lg:grid lg:grid-cols-[17rem_1fr]">
      <a href="#main" className="sr-only z-50 rounded-control bg-surface px-4 py-2 font-bold focus:not-sr-only focus:fixed focus:top-2 focus:left-2">
        {m.app.skipToContent}
      </a>
      <aside className="sticky top-0 hidden h-dvh overflow-y-auto flex-col gap-6 border-r border-line bg-surface px-4 py-6 lg:flex">
        <Link href="/home" className="px-3" aria-label={m.app.name}>
          <Wordmark />
        </Link>
        <nav aria-label={m.nav.main} className="flex flex-1 flex-col gap-1">
          {items.map((it) => (
            <Link
              key={it.href}
              href={it.href}
              aria-current={active(it.href) ? "page" : undefined}
              className={cn(
                "flex min-h-12 items-center gap-3 rounded-control border-2 border-transparent px-3 font-bold text-ink-muted transition-colors hover:bg-surface-muted hover:text-ink",
                active(it.href) && "border-brand/40 bg-brand-soft text-brand-ink hover:bg-brand-soft",
              )}
            >
              <it.icon className="size-6 shrink-0" aria-hidden />
              {it.label}
            </Link>
          ))}
        </nav>
        <button
          type="button"
          onClick={onSignOut}
          className="flex min-h-12 items-center gap-3 rounded-control px-3 font-bold text-ink-muted hover:bg-surface-muted hover:text-ink"
        >
          <LogOut className="size-6" aria-hidden />
          {m.nav.signOut}
        </button>
      </aside>

      <div className="flex min-w-0 flex-col">
        <header className="sticky top-0 z-30 flex h-14 items-center justify-between border-b border-line bg-canvas/90 px-4 backdrop-blur lg:hidden">
          <Link href="/home" aria-label={m.app.name}>
            <LogoMark className="size-8" />
          </Link>
          <div className="flex items-center gap-1">
            <Link
              href="/profile"
              className="flex size-11 items-center justify-center rounded-control text-ink-muted hover:bg-surface-muted"
              aria-label={m.nav.profile}
            >
              <User className="size-5" aria-hidden />
            </Link>
            <Link
              href="/progress"
              className="flex size-11 items-center justify-center rounded-control text-ink-muted hover:bg-surface-muted"
              aria-label={m.nav.progress}
            >
              <LineChart className="size-5" aria-hidden />
            </Link>
            <Link
              href="/settings"
              className="flex size-11 items-center justify-center rounded-control text-ink-muted hover:bg-surface-muted"
              aria-label={m.nav.settings}
            >
              <Settings className="size-5" aria-hidden />
            </Link>
          </div>
        </header>
        <main id="main" tabIndex={-1} className="mx-auto w-full max-w-4xl flex-1 px-4 pt-6 pb-28 outline-none sm:px-6 lg:px-10 lg:pt-10 lg:pb-12">
          {children}
        </main>
      </div>

      <nav aria-label={m.nav.main} className="fixed inset-x-0 bottom-0 z-30 border-t border-line bg-surface pb-[env(safe-area-inset-bottom)] lg:hidden">
        <ul className="mx-auto grid max-w-lg grid-cols-5">
          {items
            .filter((i) => i.mobile)
            .map((it) => (
              <li key={it.href}>
                <Link
                  href={it.href}
                  aria-current={active(it.href) ? "page" : undefined}
                  className={cn(
                    "flex min-h-16 flex-col items-center justify-center gap-0.5 text-[0.7rem] font-bold text-ink-subtle",
                    active(it.href) && "text-brand",
                  )}
                >
                  <it.icon className="size-6" aria-hidden />
                  <span className="max-w-full truncate px-1">{it.label}</span>
                </Link>
              </li>
            ))}
        </ul>
      </nav>
    </div>
  );
}
