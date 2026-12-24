# Product Brief

## Purpose

Duoslav is an English learning platform that guides learners from no prior knowledge to advanced proficiency through a clear, structured path. Learners should understand what they will learn, why an answer is wrong, what needs reviewing, and what to do next. Aim for Duolingo-level usability and polish with an original visual identity.

## Learners and languages

The initial audience is Turkish- and Russian-speaking English learners. Interface language, explanation language, and target learning language are separate fields. Turkish explanations must not silently count as Russian content just because the interface is Russian; track missing translations explicitly. English examples and answers remain independent of interface language.

## Learning journey

1. The learner registers and chooses a goal, daily study time, and English variant.
2. They start from the beginning or take a placement test.
3. The home screen shows their daily goal, due reviews, and next lesson.
4. They open a lesson from the learning path and study explanations and examples.
5. They complete varied exercises and receive explanatory feedback on each answer.
6. The results screen shows learning outcomes, mistakes, and the next step.
7. Vocabulary cards, dialogues, and scheduled reviews reinforce learning.
8. Checkpoints and level tests assess knowledge before further progression.

## Scope

Migrate all existing Pre-A1–C1 content. C2 is an expansion target in the detailed requirements; missing content requires planning, creation, editorial review, and testing. Displaying a level does not establish that it is complete.

Preserve every legacy question type. Assess minor typos, answer alternatives, contractions, and American/British variants according to the purpose of each question. Do not assess open-ended writing using the same method as a single-answer question.

## Screens

Registration and login; onboarding preferences; placement test; home; learning path; explanations; lesson player; lesson results; vocabulary; review; dialogues; tests; progress; profile; settings; issue reporting; and authorized content management.

## Quality

Most lessons should fit into focused 3–10 minute sessions; splitting content must not lose source material. Progress saves automatically. Design mobile-first with keyboard access, screen reader support, sufficient contrast, and reduced-motion preferences. Never communicate feedback through color alone.

Provide alternative activities for learners who cannot listen or use a microphone. Speaking and pronunciation features require real integrations; speech-to-text alone must not be presented as pronunciation scoring.

## Account protection and email

Use Cloudflare Turnstile to protect registration, password login, password-reset requests, and verification-email resend requests. Show clear retry states without losing form input. Use Resend for localized Turkish/Russian verification, password-reset, and required account/security emails. Do not introduce marketing email as part of this requirement.

## Content and learner trust

Learners can report incorrect questions; editor changes are versioned. A learner may save a suggested answer as a personal note, but this must not automatically modify global answer keys or official test results. Expert approval requires human expert review.

The full detailed requirements are preserved in REQUIREMENTS.md. Phased development does not cancel later requirements. Friendship and leaderboard features are conditional scope; subscriptions and AI chat are not mandatory additions to the current requirements list.
