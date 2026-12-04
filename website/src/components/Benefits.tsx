import {
  Flame,
  GitBranch,
  HardDrive,
  Lock,
  Network,
  TerminalSquare,
} from 'lucide-react';
import { BlurTextReveal, SectionOverline, SmoothReveal } from './ui';

const CAPABILITIES = [
  {
    icon: GitBranch,
    title: 'Saved history you can undo',
    description:
      'Every save records what your AI learned and what files changed, so you can look back, branch off, or undo mistakes anytime.',
  },
  {
    icon: Lock,
    title: 'Keep forever or lock read-only',
    description:
      'Pin rules with aif tv so they never fade while your AI can still update them—or make them strictly read-only with aif --locked and aif tv --locked.',
  },
  {
    icon: Flame,
    title: 'Focused helper agents (/larp)',
    description:
      'Spin up a 24-hour helper agent with hand-picked context for one tiny job—like an adversarial code review—then keep what works or let it expire.',
  },
  {
    icon: HardDrive,
    title: 'Clean project folders & custom levels',
    description:
      'Chats live inside .aif/projects/<name>/ sorted into tv, int16, int8, and int2 folders—or any custom detail level you pick like int4, int5, or int6—while code changes stay tiny in .aif/objects/.',
  },
  {
    icon: Network,
    title: 'Share notes across projects',
    description:
      'Link specific notes between folders with read-only keys so projects share rules without leaking private details.',
  },
  {
    icon: TerminalSquare,
    title: 'Simple terminal screen',
    description:
      'Run aif in your terminal to browse saved notes, inspect file changes, merge tests, and run quick commands without memorizing flags.',
  },
];

export function Benefits() {
  return (
    <section
      id="overview"
      aria-labelledby="overview-heading"
      className="border-b border-border-subtle py-20 sm:py-24"
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="max-w-2xl">
          <SmoothReveal>
            <SectionOverline>01. Why AIF</SectionOverline>
          </SmoothReveal>
          <BlurTextReveal
            as="h2"
            id="overview-heading"
            text="A cleaner replacement for messy notes"
            className="mt-3 font-serif text-3xl font-medium leading-[1.18] tracking-[-0.02em] text-ink-primary sm:text-4xl"
          />
          <BlurTextReveal
            as="p"
            delay={0.18}
            text="Plain text notes pile up until your AI gets confused by old info. AIF keeps key facts sharp, shrinks old chatter automatically, and encrypts everything on your device."
            className="mt-4 text-base leading-relaxed text-ink-secondary"
          />
        </div>

        <div className="mt-12 grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
          {CAPABILITIES.map((item, idx) => {
            const Icon = item.icon;
            return (
              <SmoothReveal key={item.title} delay={0.05 * idx} className="flex">
                <article className="group surface-elevated card-interactive flex w-full flex-col rounded-2xl p-6">
                  <div className="inline-flex h-10 w-10 items-center justify-center rounded-lg border border-border-subtle bg-surface-inset text-accent transition-all duration-200 ease-out group-hover:scale-105 group-hover:border-accent/45 group-hover:bg-accent/12">
                    <Icon className="h-5 w-5" strokeWidth={1.75} aria-hidden="true" />
                  </div>
                  <h3 className="mt-5 text-base font-semibold tracking-[-0.01em] text-ink-primary transition-colors duration-200 group-hover:text-accent-hover">
                    {item.title}
                  </h3>
                  <p className="mt-2 text-sm leading-relaxed text-ink-muted transition-colors duration-200 group-hover:text-ink-secondary">
                    {item.description}
                  </p>
                </article>
              </SmoothReveal>
            );
          })}
        </div>
      </div>
    </section>
  );
}
