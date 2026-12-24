import type { components } from "./schema";
/**
 * Frontend view model. contracts/openapi.yaml (owned by the backend) is the source of
 * truth for the wire format; schema.d.ts is generated from it and http.ts maps it to
 * these types. Fields the contract does not provide yet are optional/nullable here and
 * the UI degrades honestly (see ApiCapabilities). This is not a competing contract.
 */
export type Locale = "tr" | "ru";
export type StudyItem = components["schemas"]["StudyItem"];
export type EnglishVariant = "us" | "uk";
export type ThemePreference = "system" | "light" | "dark";
export type Role = "learner" | "editor" | "admin";
export type LearningGoal = "daily" | "travel" | "work" | "study" | "exam" | "culture";
export type StudyMinutes = 5 | 10 | 15 | 20 | 30 | 60;
export type DailyGoalXp = 20 | 30 | 50;

export type Preferences = {
  interfaceLocale: Locale;
  englishVariant: EnglishVariant;
  timezone: string;
  dailyGoalXp: DailyGoalXp;
  studyMinutes: StudyMinutes;
  goal: LearningGoal | null;
  theme: ThemePreference;
  soundEffects: boolean;
  reduceMotion: boolean;
  reminders: boolean;
  slowAudio: boolean;
};

export type User = {
  id: string;
  email: string;
  displayName: string | null;
  emailVerified: boolean;
  roles: Role[];
  onboarded: boolean;
  createdAt: string;
  preferences: Preferences;
  /** Diagnostic placement recommendation saved on the account (not a certificate). */
  placement?: PlacementResult | null;
};
export type PlacementResult = { cefr: string; startLessonId: string | null };

export type UnitKind = "grammar" | "vocab" | "real" | "skills" | "checkpoint" | "test" | "placement" | "review";
export type LessonStatus = "completed" | "in_progress" | "available" | "locked";

export type PathLesson = {
  id: string;
  legacyId: number | null;
  kind: UnitKind | null;
  title: string;
  recall: string | null;
  questionCount: number;
  status: LessonStatus;
  bestAccuracy: number | null;
  translationMissing: boolean;
};
export type PathModule = { id: string; title: string; translationMissing: boolean; lessons: PathLesson[] };
export type PathLevel = {
  id: string;
  cefr: string;
  title: string;
  description: string;
  /** False when the level exists as a target but has no published content (e.g. C2). */
  contentAvailable: boolean;
  modules: PathModule[];
};
export type LearningPath = { levels: PathLevel[] };

export type Streak = { current: number; longest: number; activeToday: boolean };
export type DailyGoal = { targetXp: number; earnedXp: number; date: string };
export type Dashboard = {
  level: { cefr: string; title: string } | null;
  totalXp: number;
  streak: Streak;
  dailyGoal: DailyGoal;
  dueReviews: number;
  nextLesson: (PathLesson & { moduleTitle: string | null; levelCefr: string }) | null;
  resume: { sessionId: string; lessonId: string; lessonTitle: string; answered: number; total: number } | null;
};

export type VocabEntry = {
  word: string;
  meaning: string;
  example?: string;
  collocations?: string;
  note?: string;
  dictionaryUrl?: string;
};
export type LessonExplanation = {
  studyItems?: StudyItem[];
  /** Free-form explanation text (the contract's single explanation field). */
  body?: string;
  rule?: string;
  use?: string;
  form: string[];
  tip?: string;
  covers?: string;
  text: string[];
  examples: { en: string; translation: string }[];
  dialogue: string[];
  mistakes: { wrong: string; right: string; why: string }[];
  vocabulary: VocabEntry[];
  /** Free-text note about a frequent learner error (legacy single-field form). */
  mistakeNote?: string;
  sources?: components["schemas"]["TeachingSource"][];
  outcomes?: string[];
  editorialStatus?: string;
};
/** A source activity the learner cannot do yet; shown explicitly, never silently dropped. */
export type UnavailableActivity = { id: string; type: QuestionType; reason: "requires_media" | "requires_review" };
export type LessonDetail = {
  id: string;
  contentVersion: string;
  kind: UnitKind | null;
  levelCefr: string;
  title: string;
  recall: string;
  questionCount: number;
  contentLocale: Locale;
  translationMissing: boolean;
  /** Translation exists but has not been reviewed by an editor. */
  translationUnreviewed?: boolean;
  explanation: LessonExplanation;
  /** Activities that exist in the source but cannot be done yet (missing media / pending review). */
  unavailableCount: number;
  unavailable: UnavailableActivity[];
  /** Answers already recorded in an active session for this lesson, if any. */
  resumeAnswered?: number;
  writingTasks?: { id: string; prompt: string }[];
};

export type QuestionType =
  /** Answer a question aloud (transcribed in the browser) or by typing; feedback, not a score. */
  | "speak"
  /** Hear a device-voice sentence and choose its meaning / type its missing word. */
  | "listen_choose"
  | "listen_gap"
  | "fill"
  | "mc"
  | "meaning"
  | "fix"
  | "tr"
  | "order"
  | "ask"
  | "reply"
  | "transform"
  | "dict"
  | "write"
  /** Generated practice: pair words and meanings, spell from letters, fill a text from a word bank. */
  | "match"
  | "anagram"
  | "cloze";

export type AudioSource = {
  src: string | null;
  slowSrc: string | null;
  /**
   * Text voiced locally by Kokoro-82M instead of a recording: practice listening
   * items from the API (which earn no XP, D-028) or development fixtures. Lessons never get it.
   */
  speechText?: string;
  variants?: Partial<Record<EnglishVariant, { src: string; slowSrc: string | null }>>;
};

/** Question as served to the learner: never contains the answer key. */
export type Question = {
  readingContext?: string;
  id: string;
  type: QuestionType;
  prompt: string;
  options: string[] | null;
  tokens: string[] | null;
  audio: AudioSource | null;
  availability: "ready" | "requires_media" | "requires_review";
  /** Dictation that offers the explicit "I cannot listen now" alternative. */
  canSkipListening?: boolean;
  /** Why a daily-practice item was chosen (review, weak point, follow-up after a mistake, ...). */
  focus?: { kind: FocusKind; title: string | null } | null;
};
export type FocusKind = "recent" | "review" | "weak" | "vocabulary" | "follow_up" | "listening" | "speaking";
export type ErrorType = components["schemas"]["ErrorType"];

export type Verdict = "correct" | "accepted_with_guidance" | "partial" | "incorrect" | "self_review" | "skipped";
export type GuidanceKind = "apostrophe" | "typo" | "spelling_variant" | "capitalization" | "punctuation" | "standard_spelling";
export type Assessment = {
  questionId: string;
  verdict: Verdict;
  /** Exactly what the learner submitted, unmodified. */
  submitted: string;
  /** Standard spelling of the matched answer, shown as guidance. */
  canonical: string | null;
  acceptedAnswers: string[];
  explanation: string | null;
  guidance: GuidanceKind[];
  xpAwarded?: number;
  /** For open-ended writing: sample answer and checklist instead of a score. */
  sample?: string | null;
  checklist?: string[];
  /** Classified mistake and its short level-appropriate reminder. */
  errorType?: ErrorType | null;
  errorHint?: string | null;
  /** Daily practice inserted a different question on the same point a few items later. */
  followUpQuestionId?: string | null;
  /** Per-item correctness for matching and word-bank exercises. */
  itemResults?: boolean[] | null;
  /** Spoken answers: up to three points and the model answer. */
  speakingFeedback?: SpeakingFeedback | null;
  studyItem?: StudyItem;
};
export type SpeakingFeedback = {
  issues: { code: string; message: string }[];
  wordCount: number;
  wordsPerMinute: number | null;
  modelAnswer: string;
};
export type SpeakingPrompt = { id: string; question: string };

export type SessionMode = "lesson" | "review" | "placement" | "vocabulary" | "daily" | "listening" | "dialogue";
export type LessonSession = {
  id: string;
  lessonId: string | null;
  mode: SessionMode;
  status: "active" | "completed";
  contentVersion: string | null;
  /** Only questions the learner can answer now (availability "ready"). */
  questions: Question[];
  /** Server record of answered questions; assessments may be unknown after a reload. */
  answeredQuestionIds: string[];
  answers: Assessment[];
};

export type LessonResult = {
  sessionId: string;
  lessonId: string | null;
  mode: SessionMode;
  correct: number;
  total: number;
  accuracy: number;
  passed: boolean;
  xpEarned: number;
  streak: Streak & { extendedToday: boolean };
  dailyGoal: DailyGoal;
  mistakes: { questionId: string; prompt: string; submitted: string; canonical: string | null; explanation: string | null }[];
  next: { lessonId: string; title: string } | null;
  /** Source activities excluded from this result because they are not assessable yet. */
  excludedActivities?: number;
  placement?: PlacementResult | null;
  /** Dictations recorded as "cannot listen now": no XP and no accuracy credit. */
  skippedActivities?: number;
};

export type VocabularyItem = VocabEntry & {
  studyItems?: StudyItem[];
  id: string;
  lessonId: string;
  lessonTitle: string;
  levelCefr: string;
  strength: number;
  due: boolean;
};
export type VocabularyPage = { items: VocabularyItem[]; total: number };

export type ReviewSummary = {
  dueCount: number;
  mistakeCount: number;
  items: { questionId: string; prompt: string; lessonTitle: string; lastAnsweredAt: string }[];
};

export type ProgressOverview = {
  totalXp: number;
  lessonsCompleted: number;
  /** null when the backend does not report it yet. */
  questionsAnswered: number | null;
  accuracy: number | null;
  wordsLearned: number | null;
  streak: Streak;
  levels: { cefr: string; completed: number; total: number; contentAvailable: boolean }[];
  activity: { date: string; xp: number }[];
};

export type ReportKind = "answer_rejected" | "content_error" | "audio_problem" | "other";
export type ContentReport = {
  id: string;
  questionId: string | null;
  lessonId: string | null;
  kind: ReportKind;
  message: string;
  submitted: string | null;
  status: "open" | "resolved" | "dismissed";
  /** Staff note explaining how the report was handled. */
  resolution?: string | null;
  createdAt: string;
};

/** Editor view of a lesson's versioned source record (includes answer keys; staff only). */
export type CorrectionSource = {
  lessonId: string;
  legacyId: number;
  title: string;
  levelId: string;
  contentVersion: string;
  translationStatus: string;
  questions: { id: string; type: string; availability: string; answers: number }[];
  /** The full record as returned by the backend; edited as JSON and sent back unchanged in shape. */
  payload: Record<string, unknown>;
};
export type CorrectionDraft = {
  draftId: string;
  lessonId: string;
  baseVersion: string;
  /** Null once the author's account has been deleted (published content keeps nullable attribution). */
  authorId: string | null;
  reason: string;
  publishedBy: string | null;
  reviewNote: string | null;
  questionCount: number;
};
export type AdminLessonRow = {
  id: string;
  title: string;
  kind: UnitKind;
  levelCefr: string;
  questionCount: number;
  state: "draft" | "in_review" | "published";
  translationMissing: boolean;
  legacyRef: string | null;
};

export type WritingSubmission = components["schemas"]["WritingSubmission"];
export type SubmitWriting = components["schemas"]["SubmitWriting"];
export type ReviewWriting = components["schemas"]["ReviewWriting"];
export type NewLessonDraft = components["schemas"]["NewLessonDraft"];
export type CreateNewLesson = components["schemas"]["CreateNewLesson"];

export type LearningInsights = components["schemas"]["LearningInsights"];

/** Today's steps, decided by the backend: the next new lesson, then mixed practice. */
export type DailyPlan = {
  /** inProgress: the learner's unfinished lesson, which comes before a new one. */
  lesson: { lessonId: string; title: string; levelCefr: string; inProgress: boolean } | null;
  lessonCompletedToday: boolean;
  practice: { availableItems: number; activeSessionId: string | null; completedToday: boolean };
  dueTopics: number;
  weakTopics: number;
  /** Prerequisite concepts of today's lesson where results are weak; guidance only. */
  prerequisiteGaps: { id: string; title: string }[];
};
export type TopicBand = components["schemas"]["LearningTopic"]["band"];
export type TopicInsight = {
  lessonId: string;
  title: string;
  levelCefr: string;
  mastery: number;
  band: TopicBand;
  learned: boolean;
  due: boolean;
  attempts: number;
  accuracy: number;
  commonError: ErrorType | null;
};
export type SkillKey = "grammar" | "vocabulary" | "reading" | "listening" | "speaking" | "writing";
export type LearningProfile = {
  /** 0–100; null when the skill is not measured yet (never estimated). */
  skills: Record<SkillKey, number | null>;
  answered: number;
  accuracy: number | null;
  wordsLearned: number;
  topicsLearned: number;
  weakTopics: TopicInsight[];
  strongTopics: TopicInsight[];
  reviewTopics: TopicInsight[];
  /** Grammar concepts with weak results across every lesson that practises them. */
  weakConcepts: { id: string; title: string; score: number; attempts: number }[];
  errors: { type: ErrorType; count: number }[];
};

export type WordStatus = "new" | "learning" | "learned";
/** Ten curriculum words studied together; counts are the learner's progress. */
export type VocabularyGroupSummary = {
  id: string;
  levelCefr: string;
  size: number;
  new: number;
  learning: number;
  learned: number;
  due: number;
  lessons: string[];
};
export type VocabularyCard = {
  studyItems?: StudyItem[];
  id: string;
  word: string;
  meaning: string;
  example: string | null;
  /** Null until reviewed translations exist; never machine-filled. */
  exampleTranslation: string | null;
  collocations: string | null;
  note: string | null;
  lessonTitle: string;
  status: WordStatus;
  due: boolean;
};
export type VocabularyGroup = { id: string; levelCefr: string; words: VocabularyCard[] };

export type ListeningExercise = "mixed" | "meaning" | "dictation" | "gap";
export type ListeningOptions = { level?: string; lessonId?: string; exercise?: ListeningExercise };
export type ListeningCatalogue = {
  locale: Locale;
  total_questions: number;
  units: { lesson_id: string; title: string; level: string; question_count: number; meaning_count: number; dictation_count: number; gap_count: number }[];
};
