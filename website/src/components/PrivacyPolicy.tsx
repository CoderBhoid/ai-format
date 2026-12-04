import React from 'react';
import { ArrowLeft, ShieldCheck } from 'lucide-react';
import { SectionOverline } from './ui';

interface PrivacyPolicyProps {
  onNavigate: (to: string) => void;
}

export function PrivacyPolicy({ onNavigate }: PrivacyPolicyProps) {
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
          Privacy Policy
        </h1>
        <p className="mt-4 text-sm text-ink-muted">
          <strong className="font-semibold text-ink-secondary">Effective Date:</strong> July 13, 2026
          {' · '}
          Applies to <bdi>ai.sednium.com</bdi>, <bdi>sednium.com</bdi>, and the AIF (<code className="font-mono text-ink-secondary">.ai</code>) ecosystem.
        </p>
      </header>

      {/* Local-First CLI Guarantee Summary */}
      <section
        aria-labelledby="aif-local-guarantee"
        className="surface-elevated mb-12 rounded-2xl p-6"
      >
        <div className="flex items-start gap-3">
          <ShieldCheck
            className="mt-0.5 h-5 w-5 shrink-0 text-accent"
            strokeWidth={1.75}
            aria-hidden="true"
          />
          <div>
            <h2
              id="aif-local-guarantee"
              className="text-base font-semibold text-ink-primary"
            >
              AIF CLI local-first privacy guarantee
            </h2>
            <p className="mt-2 text-sm leading-relaxed text-ink-secondary">
              The standalone <code className="font-mono text-ink-primary">aif</code> binary runs
              entirely offline on your device. It sends zero analytics, zero telemetry, and zero
              memory contents to Sednium Technologies or any third party. All{' '}
              <code className="font-mono text-ink-primary">.ai</code> capsules,{' '}
              <code className="font-mono text-ink-primary">.aif/objects/</code> sidecars, and
              ChaCha20-Poly1305 encryption keys (<code className="font-mono text-ink-primary">0600</code>)
              remain strictly on your local filesystem.
            </p>
          </div>
        </div>
      </section>

      {/* Sections mirrored from sednium.com/privacy */}
      <div className="space-y-10 text-base leading-[1.65] text-ink-secondary">
        <section aria-labelledby="pp-1">
          <h2 id="pp-1" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            1. Strict Privacy Standard
          </h2>
          <p className="mt-3">
            At Sednium Technologies, user privacy and infrastructure security are paramount. This
            Privacy Policy governs the strict protocols regarding how we handle the information
            processed when you interact with our network, including{' '}
            <bdi className="text-ink-primary">sednium.com</bdi> and{' '}
            <bdi className="text-ink-primary">ai.sednium.com</bdi>. By utilizing our web services,
            you explicitly consent to these practices.
          </p>
        </section>

        <section aria-labelledby="pp-2">
          <h2 id="pp-2" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            2. Information Collection &amp; Tracking
          </h2>
          <p className="mt-3">
            While we do not proactively harvest personal data, operating secure digital
            infrastructure requires systemic logging. For our hosted web properties, we utilize
            strict third-party integrations to monitor and secure our network, including:
          </p>
          <ul className="mt-4 list-disc space-y-2.5 ps-5">
            <li>
              <strong className="font-semibold text-ink-primary">Google Search Console:</strong>{' '}
              Used for monitoring domain presence, aggregate search traffic analytics, and
              identifying malicious crawl patterns.
            </li>
            <li>
              <strong className="font-semibold text-ink-primary">
                Firebase &amp; Google Cloud Infrastructure:
              </strong>{' '}
              Used across Sednium web services for cryptographic authentication, rate-limiting,
              secure data relays, and encrypted vault backups where applicable.
            </li>
          </ul>
          <p className="mt-4 text-sm text-ink-muted">
            Note: Neither Google Search Console nor Firebase/Google Cloud runs inside the
            local <code className="font-mono text-ink-secondary">aif</code> Rust binary or local{' '}
            <code className="font-mono text-ink-secondary">.ai</code> memory stores.
          </p>
        </section>

        <section aria-labelledby="pp-3">
          <h2 id="pp-3" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            3. Strict Data Usage
          </h2>
          <p className="mt-3">
            Any telemetry, logs, or authentication data processed by our web systems or third-party
            infrastructure providers are used exclusively for infrastructure security, identity
            verification, and maintaining service integrity. Sednium Technologies categorically does
            not sell, rent, trade, or distribute user data to unauthorized third parties.
          </p>
        </section>

        <section aria-labelledby="pp-4">
          <h2 id="pp-4" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            4. Security Posture &amp; Assumption of Risk
          </h2>
          <p className="mt-3">
            We implement rigorous, industry-standard cryptographic and security measures through
            Google Cloud and Firebase to defend our web infrastructure against unauthorized access,
            alteration, or destruction of data—and ChaCha20-Poly1305 AEAD + BLAKE3 integrity
            verification inside the local <code className="font-mono text-ink-primary">aif</code>{' '}
            engine. However, no digital transmission is entirely infallible. By using our services,
            you acknowledge and assume the inherent risks of digital communication.
          </p>
        </section>

        <section aria-labelledby="pp-5">
          <h2 id="pp-5" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            5. Third-Party Perimeters
          </h2>
          <p className="mt-3">
            Our infrastructure may route to or contain links to external repositories and nodes
            (such as GitHub or external font CDNs). Sednium Technologies assumes zero liability for
            the privacy practices, tracking methods, or security failures of these third-party
            environments.
          </p>
        </section>

        <section aria-labelledby="pp-6">
          <h2 id="pp-6" className="font-serif text-2xl font-medium tracking-[-0.015em] text-ink-primary">
            6. Contact &amp; Compliance
          </h2>
          <p className="mt-3">
            For inquiries regarding data compliance, security auditing, or this Privacy Policy,
            contact our core team at{' '}
            <a
              href="mailto:support@sednium.com"
              className="link-editorial font-mono text-sm text-ink-primary"
            >
              support@sednium.com
            </a>
            . You can also review our{' '}
            <a
              href="/terms"
              onClick={(e) => handleNav(e, '/terms')}
              className="link-editorial text-ink-primary"
            >
              Terms of Service
            </a>{' '}
            or the primary Sednium network policy at{' '}
            <a
              href="https://sednium.com/privacy"
              target="_blank"
              rel="noopener noreferrer"
              className="link-editorial text-ink-primary"
            >
              sednium.com/privacy
            </a>
            .
          </p>
        </section>
      </div>
    </article>
  );
}
