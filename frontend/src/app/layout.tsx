import type { Metadata, Viewport } from "next";
import { cookies, headers } from "next/headers";
import { LOCALE_COOKIE, resolveLocale } from "@/i18n/config";
import { Providers } from "@/providers";
import { themeBootScript } from "@/providers/appearance";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "Duoslav", template: "%s · Duoslav" },
  icons: { icon: "/brand/duoslav-symbol.svg" },
  description: "English from beginner to advanced, for Turkish and Russian speakers.",
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  viewportFit: "cover",
  interactiveWidget: "resizes-content",
  themeColor: [
    { media: "(prefers-color-scheme: light)", color: "#fbf8f4" },
    { media: "(prefers-color-scheme: dark)", color: "#15130f" },
  ],
};

export default async function RootLayout({ children }: { children: React.ReactNode }) {
  const jar = await cookies();
  const stored = jar.get(LOCALE_COOKIE)?.value;
  const requestHeaders = await headers();
  const locale = resolveLocale(stored, requestHeaders.get("host"), requestHeaders.get("accept-language"));
  return (
    <html lang={locale} suppressHydrationWarning>
      <body>
        <script dangerouslySetInnerHTML={{ __html: themeBootScript }} />
        <Providers locale={locale}>{children}</Providers>
      </body>
    </html>
  );
}
