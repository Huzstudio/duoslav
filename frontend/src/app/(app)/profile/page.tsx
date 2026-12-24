"use client";

import { LogOut, Mail, UserRound } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { Alert, Badge, Button, Card, CardTitle, Dialog, errorMessage, Field, Input, PasswordInput, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { clearOffline } from "@/lib/offline";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

/** Display name is stored on the backend (1–80 characters). */
function DisplayNameForm({ initial }: { initial: string }) {
  const { m } = useI18n();
  const api = useApi();
  const { setUser } = useSession();
  const [name, setName] = useState(initial);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [saved, setSaved] = useState(false);
  const trimmed = name.trim();
  return (
    <Card>
      <form
        className="flex flex-col gap-3 sm:flex-row sm:items-end"
        onSubmit={async (e) => {
          e.preventDefault();
          setPending(true);
          setError(null);
          setSaved(false);
          try {
            setUser(await api.updateProfile({ displayName: trimmed }));
            setSaved(true);
          } catch (err) {
            setError(err);
          } finally {
            setPending(false);
          }
        }}
      >
        <Field label={m.profile.displayName} className="flex-1">
          {(p) => <Input id={p.id} value={name} maxLength={80} autoComplete="nickname" onChange={(e) => setName(e.target.value)} />}
        </Field>
        <Button type="submit" variant="secondary" loading={pending} disabled={!trimmed || trimmed === initial}>
          {m.common.save}
        </Button>
      </form>
      {saved && (
        <Alert tone="success" live className="mt-3">
          {m.profile.nameSaved}
        </Alert>
      )}
      {error != null && (
        <Alert tone="danger" live className="mt-3">
          {errorMessage(error, m)}
        </Alert>
      )}
    </Card>
  );
}

export default function ProfilePage() {
  const { m, f, formatDate } = useI18n();
  const api = useApi();
  const { user, signOut } = useSession();
  const router = useRouter();
  const [confirm, setConfirm] = useState(false);
  const [password, setPassword] = useState("");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>(null);
  if (!user) return null;

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.profile.title} />
      <Card className="flex items-center gap-4">
        <span className="flex size-16 shrink-0 items-center justify-center rounded-full bg-brand-soft text-brand">
          <UserRound className="size-8" aria-hidden />
        </span>
        <div className="min-w-0">
          {user.displayName && <p className="text-xl font-extrabold break-words">{user.displayName}</p>}
          <p className="flex items-center gap-2 break-all text-ink-muted">
            <Mail className="size-4 shrink-0" aria-hidden /> {user.email}
          </p>
          <div className="mt-1 flex flex-wrap items-center gap-2">
            <Badge tone={user.emailVerified ? "success" : "warning"}>{user.emailVerified ? m.profile.verified : m.profile.unverified}</Badge>
            {user.createdAt && <span className="text-sm text-ink-subtle">{f(m.profile.memberSince, { date: formatDate(user.createdAt) })}</span>}
          </div>
        </div>
      </Card>

      <DisplayNameForm initial={user.displayName ?? ""} />

      <Button
        variant="secondary"
        className="self-start"
        onClick={async () => {
          await signOut();
          router.replace("/login");
        }}
      >
        <LogOut className="size-5" aria-hidden /> {m.nav.signOut}
      </Button>

      <Card className="border-danger/30">
        <CardTitle>{m.profile.dangerZone}</CardTitle>
        <p className="mt-1 text-ink-muted">{api.capabilities.accountDeletion ? m.profile.deleteBody : m.profile.deleteUnavailable}</p>
        {api.capabilities.accountDeletion && (
          <Button variant="danger" className="mt-4" onClick={() => setConfirm(true)}>
            {m.profile.deleteConfirm}
          </Button>
        )}
      </Card>

      <Dialog
        open={confirm}
        onClose={() => setConfirm(false)}
        title={m.profile.dangerZone}
        description={m.profile.deleteBody}
        closeLabel={m.common.close}
        footer={
          <>
            <Button variant="secondary" onClick={() => setConfirm(false)}>
              {m.common.cancel}
            </Button>
            <Button
              variant="danger"
              loading={pending}
              disabled={!password}
              onClick={async () => {
                setPending(true);
                setError(null);
                try {
                  const r = await api.deleteAccount({ password });
                  await clearOffline();
                  // Full navigation: drops every in-memory trace of the deleted account and avoids the
                  // signed-out guard redirecting to login before the outcome page is shown.
                  window.location.replace(r.cleanupPending ? "/account-deleted?cleanup=pending" : "/account-deleted");
                } catch (e) {
                  setError(e);
                  setPending(false);
                }
              }}
            >
              {m.profile.deleteConfirm}
            </Button>
          </>
        }
      >
        <Field label={m.profile.deletePassword}>
          {(p) => (
            <PasswordInput
              id={p.id}
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              showLabel={m.auth.showPassword}
              hideLabel={m.auth.hidePassword}
            />
          )}
        </Field>
        {error != null && (
          <Alert tone="danger" live>
            {errorMessage(error, m)}
          </Alert>
        )}
      </Dialog>
    </div>
  );
}
