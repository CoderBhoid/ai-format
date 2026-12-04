export type AppRoute =
  | { kind: 'home'; section?: string }
  | { kind: 'privacy' }
  | { kind: 'terms' }
  | { kind: 'error'; status: 404 | 500 | 403 | 503; requestedPath: string };

const KNOWN_SECTIONS = new Set(['overview', 'comparison', 'physics', 'workflow', 'docs']);

/**
 * Pure pathname/hash resolver supporting History API paths and hash fallbacks
 * (works identically in Vite dev server, static hosts, and single-file builds).
 */
export function resolveRoute(pathname: string, hash = ''): AppRoute {
  const cleanPath = normalizePath(pathname);
  const cleanHash = hash.replace(/^#/, '').trim();

  // Hash-based route support for single-file or static deployments without rewrites
  if (cleanPath === '/' && cleanHash.startsWith('/')) {
    return resolveRoute(cleanHash, '');
  }

  switch (cleanPath) {
    case '/':
    case '/index.html':
      return {
        kind: 'home',
        section: KNOWN_SECTIONS.has(cleanHash) ? cleanHash : undefined,
      };
    case '/privacy':
    case '/privacy-policy':
      return { kind: 'privacy' };
    case '/terms':
    case '/terms-of-service':
      return { kind: 'terms' };
    case '/error':
    case '/500':
      return { kind: 'error', status: 500, requestedPath: cleanPath };
    case '/403':
      return { kind: 'error', status: 403, requestedPath: cleanPath };
    case '/503':
      return { kind: 'error', status: 503, requestedPath: cleanPath };
    case '/404':
      return { kind: 'error', status: 404, requestedPath: cleanPath };
    default:
      return { kind: 'error', status: 404, requestedPath: cleanPath };
  }
}

export function normalizePath(pathname: string): string {
  const trimmed = pathname.trim();
  if (!trimmed || trimmed === '/') return '/';
  const collapsed = trimmed.replace(/\/+/g, '/');
  return collapsed.length > 1 && collapsed.endsWith('/')
    ? collapsed.slice(0, -1).toLowerCase()
    : collapsed.toLowerCase();
}

export interface RouteSeoMeta {
  title: string;
  description: string;
  canonicalPath: string;
  robots: 'index, follow' | 'noindex, follow';
}

export function getRouteSeo(route: AppRoute): RouteSeoMeta {
  switch (route.kind) {
    case 'home':
      return {
        title: 'AIF v4.5 — Persistent, Encrypted Memory for Any AI (.ai)',
        description:
          'One private, encrypted local file that gives any AI persistent memory, undoable history, 24-hour test spaces, and cross-project notes—offline and free.',
        canonicalPath: '/',
        robots: 'index, follow',
      };
    case 'privacy':
      return {
        title: 'Privacy Policy — AIF & Sednium Technologies',
        description:
          'Privacy policy for Sednium Technologies and the offline, zero-tracking AIF (.ai) memory tool.',
        canonicalPath: '/privacy',
        robots: 'index, follow',
      };
    case 'terms':
      return {
        title: 'Terms of Service — AIF & Sednium Technologies',
        description:
          'Terms of Service for Sednium Technologies websites and the MIT open-source AIF (.ai) tool.',
        canonicalPath: '/terms',
        robots: 'index, follow',
      };
    case 'error':
      return {
        title: `${route.status} ${getStatusLabel(route.status)} — AIF`,
        description: `HTTP ${route.status} error page for AIF by Sednium Technologies.`,
        canonicalPath: route.requestedPath,
        robots: 'noindex, follow',
      };
  }
}

export function getStatusLabel(status: 404 | 500 | 403 | 503): string {
  switch (status) {
    case 404:
      return 'Page not found';
    case 500:
      return 'Application error';
    case 403:
      return 'Access restricted';
    case 503:
      return 'Service unavailable';
  }
}
