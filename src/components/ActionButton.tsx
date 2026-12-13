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
      className={`min-h-11 rounded-md border border-slate-500 px-4 py-2 text-sm font-medium text-slate-100
        focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-sky-400
        ${unavailable ? 'cursor-not-allowed border-dashed text-slate-300' : 'hover:bg-slate-800'} ${className}`}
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
