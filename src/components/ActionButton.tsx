import type { ButtonHTMLAttributes } from 'react';

type ActionButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'aria-disabled' | 'aria-busy'> & {
  busy?: boolean;
  variant?: 'secondary' | 'primary' | 'ghost' | 'danger';
  size?: 'md' | 'sm';
};

const sizeClasses = {
  md: 'min-h-11 px-4 py-2',
  sm: 'min-h-8 px-3 py-1',
};

export function ActionButton({
  busy = false,
  disabled = false,
  variant = 'secondary',
  size = 'md',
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
      data-variant={variant}
      className={`action-button rounded-md border text-sm font-medium ${sizeClasses[size]} ${className}`}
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
