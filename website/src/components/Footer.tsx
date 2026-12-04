import React from 'react';
import { ArrowUpRight } from 'lucide-react';

interface FooterProps {
  onNavigate: (to: string) => void;
}

export function Footer({ onNavigate }: FooterProps) {
  const handleNav = (e: React.MouseEvent<HTMLAnchorElement>, to: string) => {
    e.preventDefault();
    onNavigate(to);
  };

  return (
    <footer
      aria-label="Site footer"
      className="border-t border-border-subtle bg-surface-inset"
    >
      <div className="mx-auto max-w-6xl px-4 py-16 sm:px-6 lg:px-8">
        <div className="grid grid-cols-1 gap-10 md:grid-cols-12">
          {/* Brand summary */}
          <div className="md:col-span-5">
            <a
              href="/"
              onClick={(e) => handleNav(e, '/')}
              className="group inline-flex items-center gap-2.5 text-ink-primary transition-colors duration-200 hover:text-accent-hover"
            >
              <img
                src="/icon.png"
                alt=""
                aria-hidden="true"
                width={26}
                height={26}
                className="h-6 w-6 rounded object-contain transition-transform duration-200 ease-out group-hover:scale-110"
              />
              <span className="font-serif text-lg font-medium tracking-[-0.02em]">
                AIF by Sednium Technologies
              </span>
            </a>

            <p className="mt-4 max-w-[44ch] text-sm leading-relaxed text-ink-muted">
              Private, encrypted memory and history for any AI (
              <code className="text-ink-secondary">.ai</code> v4.5). Free, open source
              under the MIT License, and built to run fast on everyday computers.
            </p>

            <p className="mt-4 text-sm text-ink-muted">
              Contact:{' '}
              <a
                href="mailto:support@sednium.com"
                className="link-editorial text-sm text-ink-secondary"
              >
                support@sednium.com
              </a>
            </p>
          </div>

          {/* Documentation links */}
          <div className="md:col-span-2">
            <h2 className="text-xs font-semibold text-ink-primary">
              Guides
            </h2>
            <ul className="mt-4 space-y-2.5 text-sm text-ink-muted">
              <li>
                <a
                  href="/#overview"
                  onClick={(e) => handleNav(e, '/#overview')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Why AIF
                </a>
              </li>
              <li>
                <a
                  href="/#comparison"
                  onClick={(e) => handleNav(e, '/#comparison')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Comparison
                </a>
              </li>
              <li>
                <a
                  href="/#physics"
                  onClick={(e) => handleNav(e, '/#physics')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Memory levels
                </a>
              </li>
              <li>
                <a
                  href="/#docs"
                  onClick={(e) => handleNav(e, '/#docs')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Docs &amp; CLI
                </a>
              </li>
            </ul>
          </div>

          {/* Official links */}
          <div className="md:col-span-3">
            <h2 className="text-xs font-semibold text-ink-primary">
              Links
            </h2>
            <ul className="mt-4 space-y-2.5 text-sm text-ink-muted">
              <li>
                <a
                  href="https://sednium.com"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="group inline-flex items-center gap-1 hover:text-ink-primary transition-colors duration-150"
                >
                  <span>Sednium Technologies</span>
                  <ArrowUpRight
                    className="h-3.5 w-3.5 transition-transform duration-200 ease-out group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/CoderBhoid/ai-format"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="group inline-flex items-center gap-1 hover:text-ink-primary transition-colors duration-150"
                >
                  <span>GitHub repository</span>
                  <ArrowUpRight
                    className="h-3.5 w-3.5 transition-transform duration-200 ease-out group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                </a>
              </li>
              <li>
                <a
                  href="https://github.com/CoderBhoid/ai-format/releases"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="group inline-flex items-center gap-1 hover:text-ink-primary transition-colors duration-150"
                >
                  <span>Downloads</span>
                  <ArrowUpRight
                    className="h-3.5 w-3.5 transition-transform duration-200 ease-out group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
                    strokeWidth={1.75}
                    aria-hidden="true"
                  />
                </a>
              </li>
            </ul>
          </div>

          {/* Legal */}
          <div className="md:col-span-2">
            <h2 className="text-xs font-semibold text-ink-primary">
              Legal
            </h2>
            <ul className="mt-4 space-y-2.5 text-sm text-ink-muted">
              <li>
                <a
                  href="/privacy"
                  onClick={(e) => handleNav(e, '/privacy')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Privacy Policy
                </a>
              </li>
              <li>
                <a
                  href="/terms"
                  onClick={(e) => handleNav(e, '/terms')}
                  className="hover:text-ink-primary transition-colors duration-150"
                >
                  Terms of Service
                </a>
              </li>
            </ul>
          </div>
        </div>

        {/* Bottom bar */}
        <div className="mt-12 flex flex-col gap-4 border-t border-border-subtle pt-8 text-xs text-ink-muted sm:flex-row sm:items-center sm:justify-between">
          <p className="tabular">
            AIF v4.5 · © 2026 Sednium Technologies. MIT License.
          </p>
          <div className="flex items-center gap-4">
            <a
              href="/terms"
              onClick={(e) => handleNav(e, '/terms')}
              className="hover:text-ink-primary transition-colors duration-150"
            >
              Terms of Service
            </a>
            <span aria-hidden="true">·</span>
            <a
              href="/privacy"
              onClick={(e) => handleNav(e, '/privacy')}
              className="hover:text-ink-primary transition-colors duration-150"
            >
              Privacy Policy
            </a>
          </div>
        </div>
      </div>
    </footer>
  );
}
