import { Check, Minus } from 'lucide-react';
import { BlurTextReveal, SectionOverline, SmoothReveal } from './ui';

interface ComparisonRow {
  feature: string;
  aif: string;
  markdown: string;
  json: string;
  vectorDb: string;
}

const ROWS: ComparisonRow[] = [
  {
    feature: 'Private encryption on disk',
    aif: 'Built in, offline',
    markdown: 'Plain text',
    json: 'Plain text',
    vectorDb: 'External server',
  },
  {
    feature: 'Keeps old notes from piling up',
    aif: 'Shrinks old notes automatically',
    markdown: 'Grows forever',
    json: 'Grows forever',
    vectorDb: 'Manual cleanup',
  },
  {
    feature: 'Keep rules forever or lock read-only',
    aif: 'aif tv (editable) + --locked (read-only)',
    markdown: 'Mixed with old notes',
    json: 'No lock',
    vectorDb: 'No lock',
  },
  {
    feature: 'History & undo',
    aif: 'Built-in saves & branches',
    markdown: 'Needs manual Git',
    json: 'None',
    vectorDb: 'None',
  },
  {
    feature: 'Safe place to try ideas',
    aif: '24-hour temporary space',
    markdown: 'Edits main file',
    json: 'Edits main file',
    vectorDb: 'Extra setup',
  },
  {
    feature: 'Share notes across projects',
    aif: 'Private read-only links',
    markdown: 'Copy & paste',
    json: 'Copy & paste',
    vectorDb: 'Shared cloud server',
  },
  {
    feature: 'Runs offline on older laptops',
    aif: 'One tiny app (4 GB RAM)',
    markdown: 'Yes',
    json: 'Yes',
    vectorDb: 'Heavy / needs internet',
  },
  {
    feature: 'Cost & privacy',
    aif: 'Free, open source, no tracking',
    markdown: 'Free',
    json: 'Free',
    vectorDb: 'Paid / hosted data',
  },
];

export function ComparisonTable() {
  return (
    <section
      id="comparison"
      aria-labelledby="comparison-heading"
      className="border-b border-border-subtle py-20 sm:py-24"
    >
      <div className="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
        <div className="max-w-2xl">
          <SmoothReveal>
            <SectionOverline>02. Comparison</SectionOverline>
          </SmoothReveal>
          <BlurTextReveal
            as="h2"
            id="comparison-heading"
            text="How .ai compares to Markdown, JSON, and Cloud DBs"
            className="mt-3 font-serif text-3xl font-medium leading-[1.18] tracking-[-0.02em] text-ink-primary sm:text-4xl"
          />
          <BlurTextReveal
            as="p"
            delay={0.18}
            text="Plain text files get messy and sit unencrypted. Cloud databases add servers and monthly bills. AIF gives you clean, private memory in organized local folders."
            className="mt-4 text-base leading-relaxed text-ink-secondary"
          />
        </div>

        <SmoothReveal delay={0.16} className="surface-elevated mt-10 overflow-hidden rounded-2xl">
          <div className="overflow-x-auto">
            <table className="w-full min-w-[640px] border-collapse text-start text-sm">
              <thead>
                <tr className="border-b border-border-subtle bg-surface-inset text-xs font-semibold">
                  <th scope="col" className="px-5 py-4 text-start font-medium text-ink-muted">
                    Feature
                  </th>
                  <th scope="col" className="px-5 py-4 text-start font-semibold text-accent">
                    AIF (.ai v4.5)
                  </th>
                  <th scope="col" className="px-5 py-4 text-start font-medium text-ink-muted">
                    Markdown (.md)
                  </th>
                  <th scope="col" className="px-5 py-4 text-start font-medium text-ink-muted">
                    JSON / Text
                  </th>
                  <th scope="col" className="px-5 py-4 text-start font-medium text-ink-muted">
                    Cloud DB
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border-subtle">
                {ROWS.map((row) => (
                  <tr
                    key={row.feature}
                    className="group transition-colors duration-200 hover:bg-surface-elevated/75"
                  >
                    <th
                      scope="row"
                      className="px-5 py-4 text-start font-medium text-ink-primary transition-colors duration-200 group-hover:text-accent-hover"
                    >
                      {row.feature}
                    </th>
                    <td className="px-5 py-4 font-medium text-ink-primary">
                      <span className="inline-flex items-center gap-2">
                        <Check
                          className="h-4 w-4 shrink-0 text-status-ok transition-transform duration-200 group-hover:scale-110"
                          strokeWidth={2}
                          aria-hidden="true"
                        />
                        <span>{row.aif}</span>
                      </span>
                    </td>
                    <td className="px-5 py-4 text-ink-muted">
                      <span className="inline-flex items-center gap-2">
                        <Minus
                          className="h-3.5 w-3.5 shrink-0 text-border-strong"
                          strokeWidth={2}
                          aria-hidden="true"
                        />
                        <span>{row.markdown}</span>
                      </span>
                    </td>
                    <td className="px-5 py-4 text-ink-muted">{row.json}</td>
                    <td className="px-5 py-4 text-ink-muted">{row.vectorDb}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </SmoothReveal>
      </div>
    </section>
  );
}
