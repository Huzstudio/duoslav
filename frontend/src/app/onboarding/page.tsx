"use client";

import { Briefcase, Clapperboard, GraduationCap, MessageCircle, Plane, Sprout, Target, Trophy } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { Wordmark } from "@/components/brand/logo";
import { LocaleSwitch } from "@/components/shell/locale-switch";
import { RequireAuth } from "@/components/shell/require-auth";
import { Alert, Button, ChoiceCard, errorMessage, ProgressBar } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { DailyGoalXp, EnglishVariant, LearningGoal, StudyMinutes } from "@/lib/api";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

const goals: { id: LearningGoal; icon: typeof Plane }[] = [
  { id: "daily", icon: MessageCircle },
  { id: "travel", icon: Plane },
  { id: "work", icon: Briefcase },
  { id: "study", icon: GraduationCap },
  { id: "exam", icon: Trophy },
  { id: "culture", icon: Clapperboard },
];
const minutes: (5 | 10 | 15 | 20)[] = [5, 10, 15, 20];
// XP goal offered by the backend (20/30/50) that matches the chosen daily study time.
const goalXpFor = (min: StudyMinutes): DailyGoalXp => (min <= 10 ? 20 : min <= 15 ? 30 : 50);

function Onboarding({ onDone }: { onDone: (target: string) => void }) {
  const { m, f } = useI18n();
  const api = useApi();
  const { setUser } = useSession();
  const router = useRouter();
  const [step, setStep] = useState(0);
  const [goal, setGoal] = useState<LearningGoal | null>(null);
  const [time, setTime] = useState<StudyMinutes>(10);
  const [variant, setVariant] = useState<EnglishVariant>("us");
  const [start, setStart] = useState<"beginning" | "placement" | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const total = 4;
  const canNext = [goal !== null, true, true, start !== null][step];

  const finish = async () => {
    if (!goal || !start) return;
    setPending(true);
    setError(null);
    try {
      const user = await api.completeOnboarding({ goal, studyMinutes: time, dailyGoalXp: goalXpFor(time), englishVariant: variant, start });
      // The guard sends onboarded users onward; tell it where, in the same render as the user update.
      const target = start === "placement" ? `/session/${(await api.startPlacement()).id}` : "/home";
      onDone(target);
      setUser(user);
      router.replace(target);
    } catch (e) {
      setError(e);
      setPending(false);
    }
  };

  const titles = [m.onboarding.goalTitle, m.onboarding.timeTitle, m.onboarding.variantTitle, m.onboarding.startTitle];

  return (
    <div className="flex min-h-dvh flex-col">
      <header className="mx-auto flex w-full max-w-2xl items-center gap-4 px-4 py-4">
        <Wordmark className="hidden text-xl sm:inline-flex" />
        <ProgressBar value={step + 1} max={total} label={f(m.onboarding.step, { n: step + 1, total })} className="flex-1" />
        <LocaleSwitch />
      </header>
      <main id="main" className="mx-auto flex w-full max-w-xl flex-1 flex-col px-4 pt-4 pb-32">
        <p className="text-sm font-bold text-ink-subtle">{f(m.onboarding.step, { n: step + 1, total })}</p>
        <h1 className="mt-1 mb-6 text-2xl font-extrabold tracking-tight text-balance sm:text-3xl" aria-live="polite">
          {titles[step]}
        </h1>
        {error != null && (
          <Alert tone="danger" live className="mb-4">
            {errorMessage(error, m)}
          </Alert>
        )}
        <div role="radiogroup" aria-label={titles[step]} className="grid animate-rise gap-3" key={step}>
          {step === 0 &&
            goals.map((g) => (
              <ChoiceCard key={g.id} selected={goal === g.id} onSelect={() => setGoal(g.id)} icon={<g.icon className="size-6 text-brand" aria-hidden />}>
                {m.onboarding.goals[g.id]}
              </ChoiceCard>
            ))}
          {step === 1 &&
            minutes.map((n) => (
              <ChoiceCard key={n} selected={time === n} onSelect={() => setTime(n)} hint={f(m.common.minutes, { n })}>
                {m.onboarding.timeOptions[String(n) as "5"]}
              </ChoiceCard>
            ))}
          {step === 2 && (
            <>
              <p className="-mt-3 mb-1 text-ink-muted">{m.onboarding.variantSub}</p>
              {(["us", "uk"] as const).map((v) => (
                <ChoiceCard
                  key={v}
                  selected={variant === v}
                  onSelect={() => setVariant(v)}
                  icon={<span className="text-xs font-black text-ink-subtle">{v.toUpperCase()}</span>}
                >
                  {m.onboarding[v]}
                </ChoiceCard>
              ))}
            </>
          )}
          {step === 3 && (
            <>
              <ChoiceCard selected={start === "beginning"} onSelect={() => setStart("beginning")} icon={<Sprout className="size-6 text-success" aria-hidden />}>
                <span className="block">{m.onboarding.fromScratch}</span>
                <span className="block text-sm font-normal text-ink-muted">{m.onboarding.fromScratchSub}</span>
              </ChoiceCard>
              <ChoiceCard
                selected={start === "placement"}
                onSelect={() => setStart("placement")}
                disabled={!api.capabilities.placement}
                icon={<Target className="size-6 text-accent" aria-hidden />}
              >
                <span className="block">{m.onboarding.placement}</span>
                <span className="block text-sm font-normal text-ink-muted">
                  {api.capabilities.placement ? m.onboarding.placementSub : m.onboarding.placementUnavailable}
                </span>
              </ChoiceCard>
            </>
          )}
        </div>
      </main>
      <footer className="fixed inset-x-0 bottom-0 border-t border-line bg-canvas/95 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))] backdrop-blur">
        <div className="mx-auto flex max-w-xl gap-3">
          {step > 0 && (
            <Button variant="secondary" size="lg" onClick={() => setStep((s) => s - 1)} disabled={pending}>
              {m.common.back}
            </Button>
          )}
          <Button size="lg" block disabled={!canNext} loading={pending} onClick={() => (step < total - 1 ? setStep((s) => s + 1) : void finish())}>
            {step < total - 1 ? m.common.continue : m.onboarding.finish}
          </Button>
        </div>
      </footer>
    </div>
  );
}

export default function OnboardingPage() {
  const [target, setTarget] = useState("/home");
  return (
    <RequireAuth onboarding="pending" onboardedTarget={target}>
      <Onboarding onDone={setTarget} />
    </RequireAuth>
  );
}
