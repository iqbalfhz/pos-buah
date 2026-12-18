interface Option<T extends string> {
    value: T;
    label: string;
}

interface Props<T extends string> {
    legend: string;
    name: string;
    options: Option<T>[];
    value: T | '';
    onChange: (value: T) => void;
    hint?: string;
    error?: string;
}

export default function RadioPills<T extends string>({
    legend,
    name,
    options,
    value,
    onChange,
    hint,
    error,
}: Props<T>) {
    return (
        <fieldset className="flex flex-col gap-1.5">
            <legend className="text-sm font-medium">{legend}</legend>
            <div className="mt-1.5 flex flex-wrap gap-2">
                {options.map((option) => (
                    <label
                        key={option.value}
                        className="cursor-pointer rounded-full bg-ink/[0.06] px-4 py-2 text-sm has-checked:bg-ink has-checked:text-paper has-focus-visible:ring-2 has-focus-visible:ring-pine/40"
                    >
                        <input
                            type="radio"
                            name={name}
                            value={option.value}
                            checked={value === option.value}
                            onChange={() => onChange(option.value)}
                            className="sr-only"
                            required
                        />
                        {option.label}
                    </label>
                ))}
            </div>
            {hint && <span className="text-sm text-ink/60">{hint}</span>}
            {error && <span className="text-sm text-brick">{error}</span>}
        </fieldset>
    );
}
