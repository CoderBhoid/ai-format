import React from 'react';
import { ArrowLeft } from 'lucide-react';
import { SectionOverline } from './ui';

interface TermsPageProps {
  onNavigate: (to: string) => void;
}

export function TermsPage({ onNavigate }: TermsPageProps) {
  const handleNav = (e: React.MouseEvent<HTMLAnchorElement>, to: string) => {
    e.preventDefault();
    onNavigate(to);
  };

  return (
    <article className="mx-auto max-w-3xl px-4 pb-24 pt-28 sm:px-6 lg:px-8">
      <div className="mb-8 flex flex-wrap items-center justify-between gap-4">
        <a
          href="/"
          onClick={(e) => handleNav(e, '/')}
          className="press-scale inline-flex min-h-[40px] items-center gap-2 rounded-lg border border-border-subtle bg-surface-card ps-3 pe-4 py-2 text-sm font-medium text-ink-secondary hover:border-border-strong hover:text-ink-primary"
        >
          <ArrowLeft className="h-4 w-4" strokeWidth={1.75} aria-hidden="true" />
          <span>Back to overview</span>
        </a>
        <SectionOverline>Legal</SectionOverline>
      </div>

      <header className="mb-10 border-b border-border-subtle pb-8">
        <h1 className="font-serif text-4xl font-medium tracking-[-0.02em] text-ink-primary sm:text-5xl">
          Terms of Service
        </h1>
        <p className="mt-4 text-sm text-ink-muted">
          <strong className="font-semibold text-ink-secondary">Effective Date:</strong> July 13, 2026
          {' · '}
          Aligned with <bdi>sednium.com/terms</bdi> and the AIF open-source license.
        </p>
      </header>

      <div className="space-y-10 text-base leading-[1.65] text-ink-secondary">
        <section aria-labelledby="tos-1">
          <h2 id="tos-1" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            1. Acceptance of Terms
          </h2>
          <p className="mt-3">
            By accessing or using the services provided by Sednium Technologies (&ldquo;Sednium,&rdquo;
            &ldquo;we,&rdquo; &ldquo;us,&rdquo; or &ldquo;our&rdquo;), you explicitly agree to be
            bound by these Terms of Service. If you do not agree to every provision of this
            agreement, you must immediately cease all use of our hosted infrastructure and web
            services.
          </p>
        </section>

        <section aria-labelledby="tos-2">
          <h2 id="tos-2" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            2. Services Description &amp; Open-Source License
          </h2>
          <p className="mt-3">
            Sednium provides digital infrastructure, documentation portals, and open-source
            developer tools including the AIF (<code className="font-mono text-ink-primary">.ai</code>)
            engine. Use, modification, and redistribution of the open-source{' '}
            <code className="font-mono text-ink-primary">ai-format</code> source repository are
            governed by the MIT License (<code className="font-mono text-ink-primary">LICENSE.md</code>).
            For hosted web services, we reserve the right to modify, suspend, or revoke access at
            our discretion.
          </p>
        </section>

        <section aria-labelledby="tos-3">
          <h2 id="tos-3" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            3. Strict User Obligations
          </h2>
          <p className="mt-3">
            You agree to use our web infrastructure strictly for lawful purposes. You are prohibited
            from: (a) attempting to breach, probe, or test the vulnerability of our hosted security
            measures; (b) disrupting or intercepting our network traffic; or (c) deploying abusive
            automated scraping against our servers.
          </p>
        </section>

        <section aria-labelledby="tos-4">
          <h2 id="tos-4" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            4. Cryptographic Key Responsibility
          </h2>
          <p className="mt-3">
            The <code className="font-mono text-ink-primary">aif</code> binary encrypts memory
            capsules locally using keys stored on your machine. Sednium Technologies never receives,
            escrows, or recovers your keys. Losing your local key file renders encrypted{' '}
            <code className="font-mono text-ink-primary">.ai</code> archives permanently unreadable.
          </p>
        </section>

        <section aria-labelledby="tos-5">
          <h2 id="tos-5" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            5. Limitation of Liability
          </h2>
          <p className="mt-3">
            Under no circumstances shall Sednium Technologies, its core crew, or affiliates be held
            liable for any direct, indirect, incidental, punitive, special, or consequential damages
            arising out of your use or inability to use our services. Our services and software are
            provided strictly on an &ldquo;as is&rdquo; and &ldquo;as available&rdquo; basis without
            warranties of any kind, express or implied.
          </p>
        </section>

        <section aria-labelledby="tos-6">
          <h2 id="tos-6" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            6. Governing Law
          </h2>
          <p className="mt-3">
            These Terms of Service and any separate agreements whereby we provide you services shall
            be governed by, and construed strictly in accordance with, the laws of the Government of
            India and its Constitution, without regard to its conflict of law provisions.
          </p>
        </section>

        <section aria-labelledby="tos-7">
          <h2 id="tos-7" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            7. Contact Information
          </h2>
          <p className="mt-3">
            For legal inquiries, abuse reports, or questions regarding these terms, contact us at{' '}
            <a
              href="mailto:support@sednium.com"
              className="link-editorial font-mono text-sm text-ink-primary"
            >
              support@sednium.com
            </a>
            . Read our{' '}
            <a
              href="/privacy"
              onClick={(e) => handleNav(e, '/privacy')}
              className="link-editorial text-ink-primary"
            >
              Privacy Policy
            </a>{' '}
            for details on data handling.
          </p>
        </section>
      </div>
    </article>
  );
}
