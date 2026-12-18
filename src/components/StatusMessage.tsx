import type { ReactNode } from 'react';

type StatusMessageProps = {
  tone: 'pending' | 'ready' | 'success' | 'error';
  children: ReactNode;
  id?: string;
  role?: 'status' | 'alert';
};

export function StatusMessage({ tone, children, id, role = 'status' }: StatusMessageProps) {
  return (
    <p
      id={id}
      role={role}
      aria-atomic="true"
      data-tone={tone}
      className="status-message rounded-md border px-4 py-3 leading-relaxed"
    >
      {children}
    </p>
  );
}
