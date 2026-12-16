import type { ButtonHTMLAttributes } from 'react';

type ActionButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'aria-disabled' | 'aria-busy'> & {
  busy?: boolean;
};

export function ActionButton({
  busy = false,
  disabled = false,
  type = 'button',
  className = '',
  onClick,
  children,
  ...props
}: ActionButtonProps) {
  const unavailable = busy || disabled;

  return (
    <button
      {...props}
      type={type}
      disabled={disabled}
      aria-disabled={unavailable || undefined}
      aria-busy={busy || undefined}
      className={`action-button min-h-11 rounded-md border px-4 py-2 text-sm font-medium ${className}`}
      onClick={(event) => {
        if (unavailable) {
          event.preventDefault();
          return;
        }
        onClick?.(event);
      }}
    >
      {children}
    </button>
  );
}
