import type { ReactNode } from 'react';

const appearances = {
  pending: 'border-dashed border-slate-500 text-slate-200',
  ready: 'border-slate-600 text-slate-100',
  error: 'border-l-4 border-amber-400 text-amber-100',
} as const;

type StatusMessageProps = {
  tone: keyof typeof appearances;
  children: ReactNode;
  id?: string;
};

export function StatusMessage({ tone, children, id }: StatusMessageProps) {
  return (
    <p
      id={id}
      role="status"
      aria-atomic="true"
      className={`rounded-md border bg-slate-900 px-4 py-3 leading-relaxed ${appearances[tone]}`}
    >
      {children}
    </p>
  );
}
