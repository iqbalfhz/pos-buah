export type ButtonVariant = 'primary' | 'secondary' | 'danger';

const VARIANTS: Record<ButtonVariant, string> = {
    primary: 'bg-pine text-paper hover:bg-pine/90',
    secondary: 'bg-white/70 text-ink ring-1 ring-ink/15 hover:bg-white',
    danger: 'bg-brick text-paper hover:bg-brick/90',
};

/** Pill buttons. `large` is for the button that sends a form. */
export function buttonClass(variant: ButtonVariant = 'primary', isLarge = false): string {
    const size = isLarge ? 'px-6 py-3' : 'px-5 py-2.5 text-sm';

    return `inline-flex items-center justify-center gap-2 rounded-full font-medium whitespace-nowrap transition-colors disabled:opacity-60 ${size} ${VARIANTS[variant]}`;
}
