import React from 'react';
import { ArrowRight, ArrowUpRight, Sparkles, Terminal } from 'lucide-react';
import { AsciiExplodingStar } from './AsciiExplodingStar';
import { AGENT_PROMPT } from './DocPortal';
import { BlurTextReveal, CopyButton, SmoothReveal } from './ui';

interface HeroProps {
  onNavigate: (to: string) => void;
}

const INSTALL_CMD = 'curl -fsSL https://ai.sednium.com/install.sh | sh';

export function Hero({ onNavigate }: HeroProps) {
  const handleNav = (e: React.MouseEvent<HTMLAnchorElement>, to: string) => {
    e.preventDefault();
    onNavigate(to);
  };

  return (
    <section
      aria-labelledby="hero-heading"
      className="relative overflow-hidden border-b border-border-subtle bg-[#090808] pt-16 pb-14 sm:pt-20 sm:pb-16"
    >
      {/* Animated ASCII exploding-star logo sits at the TOP across mobile and desktop */}
      <div className="flex flex-col">
        {/* Animated ASCII Exploding Star (exact AIF logo) */}
        <div className="relative mx-auto mb-3 w-full max-w-3xl px-2 sm:mb-4 sm:px-6 lg:px-8">
          <div className="relative h-[220px] w-full overflow-hidden sm:h-[260px] md:h-[290px] lg:h-[310px]">
            <AsciiExplodingStar className="h-full w-full cursor-pointer" />
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-0"
              style={{
                background:
                  'radial-gradient(ellipse 92% 90% at 50% 50%, transparent 66%, #090808 100%)',
              }}
            />
          </div>
        </div>

        {/* Centered header text with smooth word-by-word blur-reveal */}
        <div className="relative z-10 mx-auto flex w-full min-w-0 max-w-3xl flex-col items-center px-4 text-center sm:px-6 lg:px-8">
          <BlurTextReveal
            as="h1"
            id="hero-heading"
            immediate
            delay={0.08}
            stagger={0.085}
            text="Persistent, encrypted memory for any AI"
            className="w-full font-serif text-[2rem] font-medium leading-[1.1] tracking-[-0.025em] text-ink-primary sm:text-6xl"
          />

          <BlurTextReveal
            as="p"
            immediate
            delay={0.38}
            stagger={0.028}
            text="One private, encrypted file on your computer that helps any AI remember your project, track history, test ideas safely, and stay organized—completely offline and free."
            className="mx-auto mt-4 w-full max-w-[54ch] text-base leading-[1.6] text-ink-secondary sm:mt-5 sm:text-lg"
          />

          <SmoothReveal immediate delay={0.30} className="w-full">
            <div className="mt-7 flex flex-wrap items-center justify-center gap-3 sm:mt-8">
              <a
                href="/#docs"
                onClick={(e) => handleNav(e, '/#docs')}
                className="group press-scale hover-lift cta-glow inline-flex min-h-[44px] items-center gap-2 rounded-lg bg-accent ps-5 pe-4 py-2.5 text-sm font-semibold text-ink-on-accent hover:bg-accent-hover"
              >
                <span>Get started</span>
                <ArrowRight
                  className="h-4 w-4 transition-transform duration-200 ease-out group-hover:translate-x-1"
                  strokeWidth={2}
                  aria-hidden="true"
                />
              </a>

              <a
                href="https://github.com/CoderBhoid/ai-format"
                target="_blank"
                rel="noopener noreferrer"
                className="group press-scale hover-lift inline-flex min-h-[44px] items-center gap-1.5 rounded-lg border border-border-strong bg-surface-inset px-5 py-2.5 text-sm font-medium text-ink-primary hover:border-accent/55 hover:bg-surface-card"
              >
                <span>View on GitHub</span>
                <ArrowUpRight
                  className="h-4 w-4 transition-transform duration-200 ease-out group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
                  strokeWidth={1.75}
                  aria-hidden="true"
                />
              </a>
            </div>
          </SmoothReveal>

          <SmoothReveal immediate delay={0.38} className="mt-6 w-full min-w-0 max-w-xl sm:mt-7">
            <div className="w-full rounded-xl border border-border-subtle bg-surface-inset p-1.5 transition-[border-color,box-shadow] duration-200 hover:border-border-strong hover:shadow-[0_12px_32px_-18px_rgba(249,92,75,0.4)]">
              <div className="flex w-full min-w-0 items-center justify-between gap-2 rounded-lg bg-surface-card/85 ps-3 pe-2 py-1.5">
                <div className="flex min-w-0 flex-1 items-center gap-2.5 text-start">
                  <Terminal
                    className="h-4 w-4 shrink-0 text-accent"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                  <code className="block min-w-0 flex-1 truncate text-xs text-ink-secondary sm:text-[13px]">
                    {INSTALL_CMD}
                  </code>
                </div>
                <CopyButton
                  text={INSTALL_CMD}
                  label="Copy"
                  copiedLabel="Copied"
                  className="shrink-0"
                />
              </div>
            </div>

            <p className="mt-3 mb-2 text-xs text-ink-muted">
              or prompt this to your agent
            </p>

            {/* Alternative: Prompt your agent one-liner mimicking the curl box (copies full unmodified AGENT_PROMPT) */}
            <div
              data-testid="hero-agent-prompt-bar"
              className="w-full rounded-xl border border-border-subtle bg-surface-inset p-1.5 transition-[border-color,box-shadow] duration-200 hover:border-border-strong hover:shadow-[0_12px_32px_-18px_rgba(249,92,75,0.4)]"
            >
              <div className="flex w-full min-w-0 items-center justify-between gap-2 rounded-lg bg-surface-card/85 ps-3 pe-2 py-1.5">
                <div className="flex min-w-0 flex-1 items-center gap-2.5 text-start">
                  <Sparkles
                    className="h-4 w-4 shrink-0 text-accent"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                  <code
                    title="Copies the full AIF setup prompt for your AI agent"
                    className="block min-w-0 flex-1 truncate text-xs text-ink-secondary sm:text-[13px]"
                  >
                    {AGENT_PROMPT.replace(/\s+/g, ' ').trim()}
                  </code>
                </div>
                <CopyButton
                  text={AGENT_PROMPT}
                  label="Copy"
                  copiedLabel="Copied"
                  className="shrink-0"
                />
              </div>
            </div>
          </SmoothReveal>
        </div>
      </div>
    </section>
  );
}
