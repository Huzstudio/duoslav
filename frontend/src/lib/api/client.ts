import type { ListeningOptions, ListeningCatalogue } from "./types";
import type {
  DailyPlan,
  SpeakingFeedback,
  SpeakingPrompt,
  VocabularyGroup,
  VocabularyGroupSummary,
  LearningInsights,
  LearningProfile,
  WritingSubmission,
  SubmitWriting,
  ReviewWriting,
  NewLessonDraft,
  CreateNewLesson,
  AdminLessonRow,
  Assessment,
  ContentReport,
  CorrectionDraft,
  CorrectionSource,
  Dashboard,
  EnglishVariant,
  LearningGoal,
  LearningPath,
  LessonDetail,
  LessonResult,
  LessonSession,
  Locale,
  SessionMode,
  StudyMinutes,
  DailyGoalXp,
  Preferences,
  ProgressOverview,
  ReportKind,
  ReviewSummary,
  User,
  VocabularyPage,
} from "./types";

export type TurnstileProof = { turnstileToken: string | null };

export type RegisterInput = TurnstileProof & { email: string; password: string; locale: Locale; timezone: string };
export type LoginInput = TurnstileProof & { email: string; password: string };
export type OnboardingInput = {
  goal: LearningGoal;
  studyMinutes: StudyMinutes;
  dailyGoalXp: DailyGoalXp;
  englishVariant: EnglishVariant;
  start: "beginning" | "placement";
};
export type SubmitAnswerInput = {
  questionId: string;
  answer: string;
  operationId: string;
  /** Learner cannot listen/speak right now: the question is recorded as skipped and not scored. */
  skip?: "cannot_listen";
  /** Which session family the id belongs to (lesson sessions and practice sessions use different routes). */
  mode?: SessionMode;
  /** Milliseconds from showing the question to submitting; feeds the learner's speed profile. */
  responseMs?: number;
};
export type ReportInput = {
  questionId: string | null;
  lessonId: string | null;
  /** Immutable lesson version the report refers to. */
  contentVersion: string | null;
  kind: ReportKind;
  message: string;
  submitted: string | null;
};

/**
 * What the current backend actually supports. Screens for unsupported features show an
 * explicit "not available yet" state instead of fake data.
 */
export type ApiCapabilities = {
  placement: boolean;
  reviewSessions: boolean;
  vocabulary: boolean;
  reports: boolean;
  admin: boolean;
  /** Whether the account's roles are reported (otherwise staff screens rely on backend 403s). */
  roles: boolean;
  /** Versioned correction drafts with independent publication review. */
  contentCorrections: boolean;
  skipListening: boolean;
  accountDeletion: boolean;
  /** Adaptive daily plan, daily practice sessions and the learning profile. */
  adaptive: boolean;
  /** Minimum password length enforced by the backend. */
  passwordMinLength: number;
};

/** Everything the UI needs from the backend. Implemented by the HTTP client and the dev-only fixture adapter. */
export interface ApiClient {
  readonly mode: "http" | "fixtures";
  readonly capabilities: ApiCapabilities;

  me(): Promise<User | null>;
  register(input: RegisterInput): Promise<{ verificationRequired: boolean }>;
  login(input: LoginInput): Promise<User>;
  logout(): Promise<void>;
  requestPasswordReset(input: TurnstileProof & { email: string }): Promise<void>;
  resetPassword(input: { token: string; password: string }): Promise<void>;
  verifyEmail(input: { token: string }): Promise<void>;
  resendVerification(input: TurnstileProof & { email: string }): Promise<void>;

  completeOnboarding(input: OnboardingInput): Promise<User>;
  updatePreferences(patch: Partial<Preferences>): Promise<User>;
  updateProfile(patch: { displayName: string }): Promise<User>;
  /** `cleanupPending` reports provider-side deletion still outstanding; never faked as done. */
  deleteAccount(input: { password: string }): Promise<{ cleanupPending: boolean }>;

  dashboard(): Promise<Dashboard>;
  learningPath(): Promise<LearningPath>;
  lesson(id: string): Promise<LessonDetail>;
  /** Starts a session or resumes the learner's active one for this lesson. */
  startLesson(lessonId: string): Promise<LessonSession>;
  startReview(): Promise<LessonSession>;
  startPlacement(): Promise<LessonSession>;
  startVocabularyPractice(): Promise<LessonSession>;
  /** Review, placement and vocabulary practice sessions (lesson sessions resume via startLesson). */
  session(sessionId: string): Promise<LessonSession>;
  submitAnswer(sessionId: string, input: SubmitAnswerInput): Promise<Assessment>;
  completeSession(sessionId: string, input: { operationId: string; mode?: SessionMode }): Promise<LessonResult>;
  abandonSession(sessionId: string): Promise<void>;

  vocabulary(query: { search: string; dueOnly: boolean }): Promise<VocabularyPage>;
  reviewSummary(): Promise<ReviewSummary>;
  progress(): Promise<ProgressOverview>;
  report(input: ReportInput): Promise<void>;

  adminLessons(): Promise<AdminLessonRow[]>;
  adminReports(): Promise<ContentReport[]>;
  adminSetReportStatus(id: string, status: ContentReport["status"], resolution: string): Promise<void>;

  correctionSource(lessonId: string): Promise<CorrectionSource>;
  createCorrectionDraft(lessonId: string, input: { baseVersion: string; payload: Record<string, unknown>; reason: string }): Promise<{ draftId: string }>;
  correctionDraft(draftId: string): Promise<CorrectionDraft>;
  publishCorrection(draftId: string, reviewNote: string): Promise<{ lessonId: string; contentVersion: string }>;
  learningInsights(): Promise<LearningInsights>;
  dailyPlan(): Promise<DailyPlan>;
  startDaily(): Promise<LessonSession>;
  listeningCatalogue(level?: string): Promise<ListeningCatalogue>;
  startListening(options: ListeningOptions): Promise<LessonSession>;
  dialogues(): Promise<import("./schema").components["schemas"]["DialogueCatalogue"]>;
  startDialogue(id: string): Promise<LessonSession>;
  irregularVerbs(): Promise<import("./schema").components["schemas"]["IrregularVerbs"]>;
  learningProfile(): Promise<LearningProfile>;
  vocabularyGroups(): Promise<VocabularyGroupSummary[]>;
  vocabularyGroup(id: string): Promise<VocabularyGroup>;
  /** Staged study of one group: match and spell 1–5, then 6–10, then recall all ten. */
  startVocabularyGroup(id: string): Promise<LessonSession>;
  speakingPrompts(lessonId: string): Promise<SpeakingPrompt[]>;
  /** Stateless check of a transcript; nothing is stored. */
  checkSpeaking(input: { promptId: string; transcript: string; durationMs?: number }): Promise<SpeakingFeedback>;
  startSpeech(input: import("./schema").components["schemas"]["SpeechStart"]): Promise<{ id: string }>;
  speechJob(id: string): Promise<import("./schema").components["schemas"]["SpeechJob"]>;
  writingSubmissions(): Promise<WritingSubmission[]>;
  submitWriting(input: SubmitWriting): Promise<WritingSubmission>;
  writingSubmission(id: string): Promise<WritingSubmission>;
  writingQueue(): Promise<WritingSubmission[]>;
  reviewWriting(id: string, input: ReviewWriting): Promise<WritingSubmission>;
  newLessonDrafts(): Promise<NewLessonDraft[]>;
  createNewLesson(input: CreateNewLesson): Promise<NewLessonDraft>;
  newLessonDraft(id: string): Promise<NewLessonDraft>;
  publishNewLesson(id: string, reviewNote: string): Promise<{ lesson_id: string; content_version: string; published: boolean }>;
}
