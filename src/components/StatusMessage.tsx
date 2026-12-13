import type { ReactNode } from 'react';

type StatusMessageProps = {
  tone: 'pending' | 'ready' | 'error';
  children: ReactNode;
  id?: string;
};

export function StatusMessage({ tone, children, id }: StatusMessageProps) {
  return (
    <p
      id={id}
      role="status"
      aria-atomic="true"
      data-tone={tone}
      className="status-message rounded-md border px-4 py-3 leading-relaxed"
    >
      {children}
    </p>
  );
}
