import { useCallback, useEffect, useState } from 'react';
import { MotionConfig } from 'framer-motion';
import { Navbar } from './components/Navbar';
import { Hero } from './components/Hero';
import { Benefits } from './components/Benefits';
import { ComparisonTable } from './components/ComparisonTable';
import { DecayTimeline } from './components/DecayTimeline';
import { Procedures } from './components/Procedures';
import { DocPortal } from './components/DocPortal';
import { Footer } from './components/Footer';
import { PrivacyPolicy } from './components/PrivacyPolicy';
import { TermsPage } from './components/TermsPage';
import { ErrorPage } from './components/ErrorPage';
import { ErrorBoundary } from './components/ErrorBoundary';
import { AppRoute, resolveRoute } from './utils/router';
import { applyRouteSeo } from './utils/seo';

function readCurrentRoute(): AppRoute {
  if (typeof window === 'undefined') {
    return { kind: 'home' };
  }
  return resolveRoute(window.location.pathname, window.location.hash);
}

export function App() {
  const [route, setRoute] = useState<AppRoute>(() => readCurrentRoute());

  const navigate = useCallback((to: string) => {
    if (typeof window === 'undefined') return;

    const [pathPart, hashPart] = to.split('#');
    const targetPath = pathPart || '/';
    const targetHash = hashPart ? `#${hashPart}` : '';
    const nextUrl = `${targetPath}${targetHash}`;

    try {
      window.history.pushState({}, '', nextUrl);
    } catch {
      window.location.hash = targetPath === '/' ? targetHash : `#${targetPath}`;
    }

    const nextRoute = resolveRoute(targetPath, targetHash);
    setRoute(nextRoute);

    if (nextRoute.kind === 'home' && nextRoute.section) {
      window.requestAnimationFrame(() => {
        const target = document.getElementById(nextRoute.section!);
        if (target) {
          target.scrollIntoView({ behavior: 'smooth', block: 'start' });
        }
      });
    } else {
      window.scrollTo({ top: 0, behavior: 'auto' });
    }
  }, []);

  useEffect(() => {
    const onPopState = () => {
      setRoute(readCurrentRoute());
    };
    window.addEventListener('popstate', onPopState);
    window.addEventListener('hashchange', onPopState);
    return () => {
      window.removeEventListener('popstate', onPopState);
      window.removeEventListener('hashchange', onPopState);
    };
  }, []);

  useEffect(() => {
    applyRouteSeo(route);
  }, [route]);

  return (
    <MotionConfig reducedMotion="user">
      <div className="min-h-dvh flex flex-col bg-canvas text-ink-primary">
        <a href="#main-content" className="skip-link">
          Skip to main content
        </a>

        <Navbar route={route} onNavigate={navigate} />

        <main id="main-content" className="flex-1">
          <ErrorBoundary onNavigate={navigate}>
            {route.kind === 'home' && (
              <>
                <Hero onNavigate={navigate} />
                <Benefits />
                <ComparisonTable />
                <DecayTimeline />
                <Procedures />
                <DocPortal />
              </>
            )}

            {route.kind === 'privacy' && <PrivacyPolicy onNavigate={navigate} />}

            {route.kind === 'terms' && <TermsPage onNavigate={navigate} />}

            {route.kind === 'error' && (
              <ErrorPage
                status={route.status}
                requestedPath={route.requestedPath}
                onNavigate={navigate}
              />
            )}
          </ErrorBoundary>
        </main>

        <Footer onNavigate={navigate} />
      </div>
    </MotionConfig>
  );
}

export default App;
