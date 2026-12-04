import test from 'node:test';
import assert from 'node:assert/strict';
import { getRouteSeo, normalizePath, resolveRoute } from './router.ts';

test('normalizePath collapses slashes and trailing slash', () => {
  assert.equal(normalizePath('/'), '/');
  assert.equal(normalizePath('/privacy/'), '/privacy');
  assert.equal(normalizePath('//TERMS//'), '/terms');
  assert.equal(normalizePath(''), '/');
});

test('resolveRoute maps home, legal pages, error pages, and unknown routes', () => {
  assert.deepEqual(resolveRoute('/', ''), { kind: 'home', section: undefined });
  assert.deepEqual(resolveRoute('/', '#docs'), { kind: 'home', section: 'docs' });
  assert.deepEqual(resolveRoute('/privacy'), { kind: 'privacy' });
  assert.deepEqual(resolveRoute('/privacy-policy/'), { kind: 'privacy' });
  assert.deepEqual(resolveRoute('/terms'), { kind: 'terms' });
  assert.deepEqual(resolveRoute('/500'), { kind: 'error', status: 500, requestedPath: '/500' });
  assert.deepEqual(resolveRoute('/does-not-exist'), {
    kind: 'error',
    status: 404,
    requestedPath: '/does-not-exist',
  });
});

test('resolveRoute supports hash fallback routes for static builds', () => {
  assert.deepEqual(resolveRoute('/', '#/privacy'), { kind: 'privacy' });
  assert.deepEqual(resolveRoute('/', '#/unknown-path'), {
    kind: 'error',
    status: 404,
    requestedPath: '/unknown-path',
  });
});

test('getRouteSeo marks error routes noindex and home/legal indexable', () => {
  assert.equal(getRouteSeo({ kind: 'home' }).robots, 'index, follow');
  assert.equal(getRouteSeo({ kind: 'privacy' }).robots, 'index, follow');
  assert.equal(getRouteSeo({ kind: 'terms' }).robots, 'index, follow');
  assert.equal(
    getRouteSeo({ kind: 'error', status: 404, requestedPath: '/missing' }).robots,
    'noindex, follow'
  );
});
