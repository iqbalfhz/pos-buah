interface Props {
    name: string;
    label: string;
    description: string;
    defaultChecked: boolean;
}

export default function CheckboxField({ name, label, description, defaultChecked }: Props) {
    return (
        <label className="flex cursor-pointer items-start gap-3 rounded-lg bg-ink/[0.04] p-4 has-focus-visible:ring-2 has-focus-visible:ring-pine/40">
            <input
                type="checkbox"
                name={name}
                value="1"
                defaultChecked={defaultChecked}
                className="mt-1 size-4 shrink-0 accent-pine"
            />
            <span>
                <span className="font-medium">{label}</span>
                <span className="mt-0.5 block text-sm text-ink/60">{description}</span>
            </span>
        </label>
    );
}
