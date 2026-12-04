import React from 'react';
import { ArrowLeft, BookOpen, RefreshCw } from 'lucide-react';
import { CopyButton, SectionOverline } from './ui';

interface ErrorPageProps {
  status: 404 | 500 | 403 | 503;
  requestedPath?: string;
  diagnosticMessage?: string;
  onNavigate: (to: string) => void;
  onReset?: () => void;
}

const ERROR_COPY: Record<
  404 | 500 | 403 | 503,
  {
    overline: string;
    heading: string;
    description: string;
    guidance: string;
  }
> = {
  404: {
    overline: 'Error 404',
    heading: 'This page does not exist',
    description:
      'The address you entered does not match any page on the AIF documentation site. It may have moved or been typed with an extra character.',
    guidance: 'Return to the overview or jump directly to the v4.5 documentation.',
  },
  500: {
    overline: 'Error 500',
    heading: 'Unable to render this view',
    description:
      'An unexpected client error interrupted rendering. Your local files and workspace data are unaffected.',
    guidance: 'Reload this view to retry, or return to the overview.',
  },
  403: {
    overline: 'Error 403',
    heading: 'Access to this resource is restricted',
    description:
      'You do not have permission to view this path on the AIF web portal.',
    guidance: 'Return to the public documentation overview or contact support@sednium.com.',
  },
  503: {
    overline: 'Error 503',
    heading: 'This service is temporarily unavailable',
    description:
      'The web portal is currently undergoing maintenance. The local aif CLI binary remains fully operational offline.',
    guidance: 'Try reloading in a moment, or check the GitHub repository for offline docs.',
  },
};

export function ErrorPage({
  status,
  requestedPath,
  diagnosticMessage,
  onNavigate,
  onReset,
}: ErrorPageProps) {
  const copy = ERROR_COPY[status];

  const handleNav = (e: React.MouseEvent<HTMLAnchorElement>, to: string) => {
    e.preventDefault();
    onReset?.();
    onNavigate(to);
  };

  const handleReload = () => {
    if (onReset) {
      onReset();
    } else {
      window.location.reload();
    }
  };

  return (
    <section
      aria-labelledby="error-page-heading"
      className="mx-auto flex min-h-[calc(100dvh-16rem)] max-w-3xl flex-col justify-center px-4 pb-24 pt-28 sm:px-6 lg:px-8"
    >
      <div className="surface-elevated rounded-2xl p-6 sm:p-10">
        <div className="flex flex-wrap items-baseline justify-between gap-4">
          <SectionOverline>{copy.overline}</SectionOverline>
          <span className="tabular text-sm font-medium text-ink-muted">
            Status {status}
          </span>
        </div>

        <h1
          id="error-page-heading"
          className="mt-4 font-serif text-3xl font-medium tracking-[-0.02em] text-ink-primary sm:text-5xl"
        >
          {copy.heading}
        </h1>

        <p className="mt-4 max-w-[65ch] text-base leading-relaxed text-ink-secondary">
          {copy.description}
        </p>

        <p className="mt-2 max-w-[65ch] text-sm leading-relaxed text-ink-muted">
          {copy.guidance}
        </p>

        {(requestedPath || diagnosticMessage) && (
          <div className="mt-6 rounded-xl border border-border-subtle bg-surface-inset p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span className="text-xs font-medium tracking-[0.04em] text-ink-muted">
                Request details
              </span>
              <CopyButton
                text={`Status: ${status}\nPath: ${requestedPath ?? '/'}${
                  diagnosticMessage ? `\nError: ${diagnosticMessage}` : ''
                }`}
                label="Copy details"
                copiedLabel="Details copied"
              />
            </div>
            <dl className="mt-3 space-y-1.5 text-xs text-ink-secondary">
              {requestedPath && (
                <div className="flex flex-wrap gap-2">
                  <dt className="text-ink-muted">path:</dt>
                  <dd className="break-all text-ink-primary">
                    <bdi>{requestedPath}</bdi>
                  </dd>
                </div>
              )}
              {diagnosticMessage && (
                <div className="flex flex-wrap gap-2">
                  <dt className="text-ink-muted">detail:</dt>
                  <dd className="break-words text-accent-soft">{diagnosticMessage}</dd>
                </div>
              )}
            </dl>
          </div>
        )}

        <div className="mt-8 flex flex-wrap items-center gap-3">
          <a
            href="/"
            onClick={(e) => handleNav(e, '/')}
            className="press-scale inline-flex min-h-[44px] items-center gap-2 rounded-lg bg-accent ps-4 pe-5 py-2.5 text-sm font-semibold text-ink-on-accent hover:bg-accent-hover"
          >
            <ArrowLeft className="h-4 w-4" strokeWidth={2} aria-hidden="true" />
            <span>Return to home</span>
          </a>

          {status === 500 || status === 503 ? (
            <button
              type="button"
              onClick={handleReload}
              className="press-scale inline-flex min-h-[44px] items-center gap-2 rounded-lg border border-border-subtle bg-surface-elevated ps-4 pe-5 py-2.5 text-sm font-medium text-ink-primary hover:border-border-strong cursor-pointer"
            >
              <RefreshCw className="h-4 w-4" strokeWidth={1.75} aria-hidden="true" />
              <span>Reload view</span>
            </button>
          ) : (
            <a
              href="/#docs"
              onClick={(e) => handleNav(e, '/#docs')}
              className="press-scale inline-flex min-h-[44px] items-center gap-2 rounded-lg border border-border-subtle bg-surface-elevated ps-4 pe-5 py-2.5 text-sm font-medium text-ink-primary hover:border-border-strong"
            >
              <BookOpen className="h-4 w-4" strokeWidth={1.75} aria-hidden="true" />
              <span>Read v4.5 docs</span>
            </a>
          )}
        </div>
      </div>
    </section>
  );
}
