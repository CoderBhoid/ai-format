import React, { useState } from 'react';
import { motion, useReducedMotion } from 'framer-motion';
import { Check, Copy } from 'lucide-react';
import { cn } from '../utils/cn';

export const SMOOTH_EASE: [number, number, number, number] = [0.22, 1, 0.36, 1];

/**
 * Clean editorial overline without decorative status dots or pills.
 */
export function SectionOverline({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <p
      className={cn(
        'text-xs font-semibold tracking-[0.06em] text-accent',
        className
      )}
    >
      {children}
    </p>
  );
}

/**
 * Smooth blur-to-sharp word-by-word appearing text reveal.
 * Respects prefers-reduced-motion by cross-fading opacity without blur or motion.
 */
export function BlurTextReveal({
  text,
  as: Tag = 'h2',
  className,
  id,
  immediate = false,
  delay = 0,
  stagger,
}: {
  text: string;
  as?: 'h1' | 'h2' | 'h3' | 'p';
  className?: string;
  id?: string;
  immediate?: boolean;
  delay?: number;
  stagger?: number;
}) {
  const prefersReduced = useReducedMotion();
  const words = text.split(' ');
  const step = stagger ?? (Tag === 'p' ? 0.03 : 0.075);

  return (
    <Tag id={id} className={className} aria-label={text}>
      {words.map((word, idx) => (
        <motion.span
          key={`${word}-${idx}`}
          aria-hidden="true"
          className="inline-block will-change-[transform,opacity,filter]"
          initial={
            prefersReduced
              ? { opacity: 0 }
              : { opacity: 0, filter: 'blur(12px)', y: 12 }
          }
          animate={
            immediate
              ? prefersReduced
                ? { opacity: 1 }
                : { opacity: 1, filter: 'blur(0px)', y: 0 }
              : undefined
          }
          whileInView={
            immediate
              ? undefined
              : prefersReduced
                ? { opacity: 1 }
                : { opacity: 1, filter: 'blur(0px)', y: 0 }
          }
          viewport={immediate ? undefined : { once: true, amount: 0.2 }}
          transition={{
            duration: prefersReduced ? 0.2 : Tag === 'p' ? 0.48 : 0.62,
            delay: delay + idx * (prefersReduced ? 0.01 : step),
            ease: SMOOTH_EASE,
          }}
        >
          {word}
          {idx < words.length - 1 ? '\u00A0' : ''}
        </motion.span>
      ))}
    </Tag>
  );
}

/**
 * Smooth blur + subtle lift entrance wrapper for blocks, cards, and paragraphs.
 */
export function SmoothReveal({
  children,
  className,
  delay = 0,
  immediate = false,
}: {
  children: React.ReactNode;
  className?: string;
  delay?: number;
  immediate?: boolean;
}) {
  const prefersReduced = useReducedMotion();

  return (
    <motion.div
      className={className}
      initial={
        prefersReduced
          ? { opacity: 0 }
          : { opacity: 0, filter: 'blur(6px)', y: 12 }
      }
      animate={
        immediate
          ? prefersReduced
            ? { opacity: 1 }
            : { opacity: 1, filter: 'blur(0px)', y: 0 }
          : undefined
      }
      whileInView={
        immediate
          ? undefined
          : prefersReduced
            ? { opacity: 1 }
            : { opacity: 1, filter: 'blur(0px)', y: 0 }
      }
      viewport={immediate ? undefined : { once: true, amount: 0.15 }}
      transition={{
        duration: prefersReduced ? 0.2 : 0.55,
        delay,
        ease: SMOOTH_EASE,
      }}
    >
      {children}
    </motion.div>
  );
}

/**
 * Copy-to-clipboard button with accessible live-region feedback and
 * crisp contextual icon crossfade (scale 0.25 -> 1, opacity 0 -> 1).
 */
export function CopyButton({
  text,
  label = 'Copy command',
  copiedLabel = 'Copied',
  className,
}: {
  text: string;
  label?: string;
  copiedLabel?: string;
  className?: string;
}) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      const area = document.createElement('textarea');
      area.value = text;
      area.setAttribute('readonly', '');
      area.style.position = 'fixed';
      area.style.opacity = '0';
      document.body.appendChild(area);
      area.select();
      document.execCommand('copy');
      document.body.removeChild(area);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    }
  };

  return (
    <button
      type="button"
      onClick={handleCopy}
      aria-label={copied ? copiedLabel : label}
      className={cn(
        'press-scale hover-lift inline-flex min-h-[36px] items-center gap-2 rounded-lg border border-border-subtle bg-surface-elevated ps-3 pe-3.5 py-1.5 font-mono text-xs font-medium text-ink-secondary hover:border-accent/55 hover:bg-surface-card hover:text-ink-primary cursor-pointer',
        className
      )}
    >
      <span className="relative inline-flex h-3.5 w-3.5 items-center justify-center" aria-hidden="true">
        <Copy
          strokeWidth={1.75}
          className={cn(
            'absolute h-3.5 w-3.5 transition-[transform,opacity,filter] duration-200 ease-out',
            copied ? 'scale-25 opacity-0 blur-[4px]' : 'scale-100 opacity-100 blur-none'
          )}
        />
        <Check
          strokeWidth={2}
          className={cn(
            'absolute h-3.5 w-3.5 text-status-ok transition-[transform,opacity,filter] duration-200 ease-out',
            copied ? 'scale-100 opacity-100 blur-none' : 'scale-25 opacity-0 blur-[4px]'
          )}
        />
      </span>
      <span aria-live="polite">{copied ? copiedLabel : label}</span>
    </button>
  );
}
