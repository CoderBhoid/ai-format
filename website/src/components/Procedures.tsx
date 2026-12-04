import { AGENT_PROMPT } from './DocPortal';
import { BlurTextReveal, CopyButton, SectionOverline, SmoothReveal } from './ui';

const STEPS = [
  {
    step: '01',
    title: 'Paste one setup prompt into your AI',
    isPromptStep: true,
    command: 'Ready to paste into Claude, Cursor, Windsurf, or any AI',
    description:
      'Your AI reads the GitHub repo, installs aif, creates your organized .aif/projects/ folder, and connects AIF to its own workflow automatically.',
  },
  {
    step: '02',
    title: 'Memory loads on every prompt',
    isPromptStep: false,
    command: '$ aif recall --core-and-bridge --json',
    description:
      'Once set up, your AI loads your project rules and recent decisions at the start of every chat—no reminders needed.',
  },
  {
    step: '03',
    title: 'Spin up focused helpers & pin or lock rules',
    isPromptStep: false,
    command: '$ aif larp "make an adversarial review" --files auth.rs  ·  aif tv  ·  aif --locked',
    description:
      'Give a helper agent one narrow job with hand-picked context, keep important rules forever with aif tv (still editable), or lock files read-only with aif --locked and aif tv --locked.',
  },
  {
    step: '04',
    title: 'Browse everything in one screen',
    isPromptStep: false,
    command: '$ aif',
    description:
      'Open the terminal dashboard anytime to browse saved notes, inspect file changes, merge tests, or check linked projects.',
  },
];

export function Procedures() {
  return (
    <section
      id="workflow"
      aria-labelledby="workflow-heading"
      className="border-b border-border-subtle py-20 sm:py-24"
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="max-w-2xl">
          <SmoothReveal>
            <SectionOverline>04. How it works</SectionOverline>
          </SmoothReveal>
          <BlurTextReveal
            as="h2"
            id="workflow-heading"
            text="Set up once, works on every prompt"
            className="mt-3 font-serif text-3xl font-medium leading-[1.18] tracking-[-0.02em] text-ink-primary sm:text-4xl"
          />
          <BlurTextReveal
            as="p"
            delay={0.18}
            text="No manual config files to write. Give your AI the setup prompt and it hooks AIF into its own workflow for you."
            className="mt-4 text-base leading-relaxed text-ink-secondary"
          />
        </div>

        <ol className="mt-12 grid grid-cols-1 gap-6 md:grid-cols-2">
          {STEPS.map((item, idx) => (
            <li key={item.step} className="flex">
              <SmoothReveal
                delay={0.07 * idx}
                className="group surface-elevated card-interactive flex w-full flex-col justify-between rounded-2xl p-6"
              >
                <div>
                  <span className="tabular text-xs font-semibold text-accent">
                    Step {item.step}
                  </span>
                  <h3 className="mt-2 font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary transition-colors duration-200 group-hover:text-accent-hover">
                    {item.title}
                  </h3>
                  <p className="mt-3 text-sm leading-relaxed text-ink-secondary">
                    {item.description}
                  </p>
                </div>
                {item.isPromptStep ? (
                  <div
                    data-testid="step1-copy-prompt-box"
                    className="mt-6 flex items-center justify-between gap-3 rounded-lg border border-border-subtle bg-surface-inset ps-3.5 pe-2 py-2 transition-colors duration-200 group-hover:border-accent/40"
                  >
                    <span className="min-w-0 flex-1 truncate text-xs text-ink-secondary">
                      {item.command}
                    </span>
                    <CopyButton
                      text={AGENT_PROMPT}
                      label="Copy prompt"
                      copiedLabel="Copied"
                      className="shrink-0"
                    />
                  </div>
                ) : (
                  <div className="mt-6 rounded-lg border border-border-subtle bg-surface-inset px-3.5 py-2.5 transition-colors duration-200 group-hover:border-accent/40">
                    <code className="block overflow-x-auto text-xs text-ink-primary">
                      {item.command}
                    </code>
                  </div>
                )}
              </SmoothReveal>
            </li>
          ))}
        </ol>
      </div>
    </section>
  );
}
