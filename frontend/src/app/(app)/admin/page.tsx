"use client";

import { Inbox, Search } from "lucide-react";
import { useMemo, useState } from "react";
import { WritingReviewPanel } from "@/components/admin/writing-review";
import { NewLessonsPanel } from "@/components/admin/new-lessons";
import { CorrectionsPanel } from "@/components/admin/corrections";
import { NotAvailable } from "@/components/shell/not-available";
import { RequireAuth } from "@/components/shell/require-auth";
import {
  Alert,
  Badge,
  Button,
  Card,
  EmptyState,
  errorMessage,
  Field,
  Textarea,
  ErrorState,
  Input,
  PageLoading,
  SectionHeading,
  Segmented,
} from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { ContentReport } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

const RESOLUTION_MIN = 5;

/** One report with a required resolution note; the backend never edits content from here. */
function ReportCard({ report: r, onChanged }: { report: ContentReport; onChanged: () => void }) {
  const { m, formatDate } = useI18n();
  const api = useApi();
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const ready = note.trim().length >= RESOLUTION_MIN;
  const setStatus = async (status: ContentReport["status"]) => {
    setBusy(true);
    setError(null);
    try {
      await api.adminSetReportStatus(r.id, status, note.trim());
      setNote("");
      onChanged();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-2">
        <Badge tone={r.status === "open" ? "warning" : r.status === "resolved" ? "success" : "neutral"}>{m.admin.reportStatus[r.status]}</Badge>
        <span className="font-bold">{m.lesson.reportKinds[r.kind]}</span>
        <span className="text-sm text-ink-subtle">{formatDate(r.createdAt)}</span>
      </div>
      {r.questionId && <p className="font-mono text-xs text-ink-subtle">{r.questionId}</p>}
      {r.submitted && (
        <p lang="en" className="text-sm">
          <span className="font-bold text-ink-muted">{m.lesson.yourAnswer}: </span>
          {r.submitted}
        </p>
      )}
      {r.message && <p>{r.message}</p>}
      {r.resolution && (
        <p className="text-sm">
          <span className="font-bold text-ink-muted">{m.admin.resolutionNote}: </span>
          {r.resolution}
        </p>
      )}
      <Field label={m.admin.resolutionNote} hint={m.admin.resolutionHint}>
        {(p) => (
          <Textarea id={p.id} aria-describedby={p.describedBy} value={note} onChange={(e) => setNote(e.target.value)} maxLength={2000} className="min-h-20" />
        )}
      </Field>
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
      <div className="flex flex-wrap gap-2">
        {r.status === "open" ? (
          <>
            <Button size="sm" variant="success" disabled={!ready} loading={busy} onClick={() => setStatus("resolved")}>
              {m.admin.resolve}
            </Button>
            <Button size="sm" variant="secondary" disabled={!ready || busy} onClick={() => setStatus("dismissed")}>
              {m.admin.dismiss}
            </Button>
          </>
        ) : (
          <Button size="sm" variant="ghost" disabled={!ready} loading={busy} onClick={() => setStatus("open")}>
            {m.admin.reopen}
          </Button>
        )}
      </div>
    </Card>
  );
}

function Admin() {
  const { m } = useI18n();
  const copy = m.writing;
  const api = useApi();
  const tabs = [
    ...(api.capabilities.admin
      ? [
          { value: "lessons" as const, label: m.admin.lessons },
          { value: "reports" as const, label: m.admin.reports },
          { value: "writing" as const, label: copy.writingTab },
          { value: "new" as const, label: copy.newTab },
        ]
      : []),
    ...(api.capabilities.contentCorrections ? [{ value: "corrections" as const, label: m.admin.corrections.tab }] : []),
  ];
  const [tab, setTab] = useState(tabs[0]?.value ?? "lessons");
  const [filter, setFilter] = useState("");
  const lessons = useQuery(() => (api.capabilities.admin ? api.adminLessons() : Promise.resolve([])), [api]);
  const reports = useQuery(() => (api.capabilities.admin ? api.adminReports() : Promise.resolve([])), [api]);
  const rows = useMemo(() => {
    const t = filter.trim().toLowerCase();
    return (lessons.data ?? []).filter((l) => !t || `${l.title} ${l.id} ${l.legacyRef}`.toLowerCase().includes(t));
  }, [filter, lessons.data]);

  if (tabs.length === 0)
    return (
      <div className="flex flex-col gap-6">
        <SectionHeading title={m.admin.title} description={m.admin.sub} />
        <NotAvailable />
      </div>
    );

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.admin.title} description={m.admin.sub} />
      {tabs.length > 1 && <Segmented label={m.admin.title} value={tab} onChange={setTab} options={tabs} />}
      {tab === "corrections" && <CorrectionsPanel />}
      {tab === "writing" && <WritingReviewPanel />}
      {tab === "new" && <NewLessonsPanel />}
      {tab === "lessons" &&
        (lessons.error ? (
          <ErrorState error={lessons.error} onRetry={lessons.reload} />
        ) : !lessons.data ? (
          <PageLoading />
        ) : (
          <>
            <label className="relative block">
              <span className="sr-only">{m.admin.filter}</span>
              <Search className="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-ink-subtle" aria-hidden />
              <Input type="search" placeholder={m.admin.filter} value={filter} onChange={(e) => setFilter(e.target.value)} className="pl-12" />
            </label>
            <Card padded={false} className="overflow-x-auto">
              <table className="w-full min-w-[40rem] text-left text-sm">
                <thead className="border-b border-line text-xs text-ink-subtle uppercase">
                  <tr>
                    <th className="px-4 py-3">{m.admin.columns.title}</th>
                    <th className="px-4 py-3">{m.admin.columns.level}</th>
                    <th className="px-4 py-3">{m.admin.columns.kind}</th>
                    <th className="px-4 py-3 text-right">{m.admin.columns.questions}</th>
                    <th className="px-4 py-3">{m.admin.columns.state}</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-line">
                  {rows.map((l) => (
                    <tr key={l.id}>
                      <td className="px-4 py-3">
                        <p className="font-semibold">{l.title}</p>
                        {l.legacyRef && <p className="font-mono text-xs text-ink-subtle">{l.legacyRef}</p>}
                        {l.translationMissing && <p className="text-xs font-semibold text-warning-ink dark:text-warning">{m.path.translationMissing}</p>}
                      </td>
                      <td className="px-4 py-3 font-bold">{l.levelCefr}</td>
                      <td className="px-4 py-3">{m.path.kinds[l.kind]}</td>
                      <td className="px-4 py-3 text-right tabular-nums">{l.questionCount}</td>
                      <td className="px-4 py-3">
                        <Badge tone={l.state === "published" ? "success" : l.state === "in_review" ? "info" : "neutral"}>{m.admin.state[l.state]}</Badge>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </Card>
          </>
        ))}
      {tab === "reports" &&
        (reports.error ? (
          <ErrorState error={reports.error} onRetry={reports.reload} />
        ) : !reports.data ? (
          <PageLoading />
        ) : reports.data.length === 0 ? (
          <EmptyState icon={<Inbox aria-hidden />} title={m.admin.noReports} />
        ) : (
          <ul className="flex flex-col gap-3">
            {reports.data.map((r) => (
              <li key={r.id}>
                <ReportCard report={r} onChanged={reports.reload} />
              </li>
            ))}
          </ul>
        ))}
    </div>
  );
}

export default function AdminPage() {
  return (
    <RequireAuth roles={["editor", "admin"]}>
      <Admin />
    </RequireAuth>
  );
}
