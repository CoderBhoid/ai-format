import React, { useEffect, useState } from 'react';
import { Menu, X } from 'lucide-react';
import { AppRoute } from '../utils/router';
import { cn } from '../utils/cn';

interface NavbarProps {
  route: AppRoute;
  onNavigate: (to: string) => void;
}

const NAV_ITEMS = [
  { label: 'Why AIF', href: '/#overview' },
  { label: 'Compare', href: '/#comparison' },
  { label: 'Levels', href: '/#physics' },
  { label: 'Docs', href: '/#docs' },
  { label: 'Privacy', href: '/privacy' },
];

export function Navbar({ route, onNavigate }: NavbarProps) {
  const [scrolled, setScrolled] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 16);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);

  useEffect(() => {
    if (!mobileOpen) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setMobileOpen(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [mobileOpen]);

  const handleLinkClick = (e: React.MouseEvent<HTMLAnchorElement>, href: string) => {
    e.preventDefault();
    setMobileOpen(false);
    onNavigate(href);
  };

  return (
    <header
      className={cn(
        'fixed inset-x-0 top-0 z-50 border-b transition-[background-color,border-color] duration-200 ease-out',
        scrolled || mobileOpen
          ? 'border-border-subtle bg-canvas/95 backdrop-blur-md'
          : 'border-transparent bg-canvas/70 backdrop-blur-sm'
      )}
    >
      <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6 lg:px-8">
        {/* Zone 1: Brand mark */}
        <a
          href="/"
          onClick={(e) => handleLinkClick(e, '/')}
          className="group inline-flex min-h-[40px] items-center gap-2.5 text-ink-primary transition-colors duration-200 hover:text-ink-primary"
          aria-label="AIF home"
        >
          <img
            src="/icon.png"
            alt=""
            aria-hidden="true"
            width={28}
            height={28}
            className="h-7 w-7 rounded-md object-contain transition-transform duration-200 ease-out group-hover:scale-110"
          />
          <span className="font-serif text-lg font-medium tracking-[-0.02em] transition-colors duration-200 group-hover:text-accent-hover">
            AIF
          </span>
          <span className="font-mono text-xs text-ink-muted transition-colors duration-200 group-hover:text-ink-secondary">
            v4.5
          </span>
        </a>

        {/* Zone 2: Primary navigation */}
        <nav aria-label="Primary" className="hidden md:flex items-center gap-6">
          {NAV_ITEMS.map((item) => {
            const isActive =
              (item.href === '/privacy' && route.kind === 'privacy') ||
              (item.href.startsWith('/#') &&
                route.kind === 'home' &&
                route.section === item.href.slice(2));
            return (
              <a
                key={item.href}
                href={item.href}
                onClick={(e) => handleLinkClick(e, item.href)}
                aria-current={isActive ? 'page' : undefined}
                className={cn(
                  'nav-link-hover whitespace-nowrap py-1 text-sm font-medium',
                  isActive ? 'text-ink-primary' : 'text-ink-muted hover:text-ink-primary'
                )}
              >
                {item.label}
              </a>
            );
          })}
        </nav>

        {/* Zone 3: Single primary CTA + mobile drawer toggle */}
        <div className="flex items-center gap-3">
          <a
            href="/#docs"
            onClick={(e) => handleLinkClick(e, '/#docs')}
            className="press-scale hover-lift cta-glow hidden sm:inline-flex min-h-[38px] items-center justify-center rounded-lg bg-accent px-4 py-2 text-sm font-semibold text-ink-on-accent hover:bg-accent-hover"
          >
            Get started
          </a>

          <button
            type="button"
            onClick={() => setMobileOpen((prev) => !prev)}
            aria-expanded={mobileOpen}
            aria-controls="mobile-navigation"
            aria-label={mobileOpen ? 'Close menu' : 'Open menu'}
            className="press-scale inline-flex h-11 w-11 items-center justify-center rounded-lg border border-border-subtle bg-surface-card text-ink-primary hover:border-border-strong md:hidden cursor-pointer"
          >
            {mobileOpen ? (
              <X className="h-5 w-5" strokeWidth={1.75} aria-hidden="true" />
            ) : (
              <Menu className="h-5 w-5" strokeWidth={1.75} aria-hidden="true" />
            )}
          </button>
        </div>
      </div>

      {/* Mobile navigation panel with overscroll containment */}
      {mobileOpen && (
        <nav
          id="mobile-navigation"
          aria-label="Mobile navigation"
          className="max-h-[calc(100dvh-4rem)] overflow-y-auto overscroll-contain border-t border-border-subtle bg-canvas px-4 py-4 md:hidden"
        >
          <ul className="flex flex-col gap-1">
            {NAV_ITEMS.map((item) => (
              <li key={item.href}>
                <a
                  href={item.href}
                  onClick={(e) => handleLinkClick(e, item.href)}
                  className="flex min-h-[44px] items-center rounded-lg px-3 text-base font-medium text-ink-secondary hover:bg-surface-card hover:text-ink-primary"
                >
                  {item.label}
                </a>
              </li>
            ))}
          </ul>
          <div className="mt-4 border-t border-border-subtle pt-4">
            <a
              href="/#docs"
              onClick={(e) => handleLinkClick(e, '/#docs')}
              className="press-scale flex min-h-[44px] w-full items-center justify-center rounded-lg bg-accent px-4 py-2.5 text-sm font-semibold text-ink-on-accent hover:bg-accent-hover"
            >
              Get started
            </a>
          </div>
        </nav>
      )}
    </header>
  );
}
