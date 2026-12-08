import type { ReactNode } from 'react';

export default function Field({
    label,
    name,
    error,
    children,
}: {
    label: string;
    name: string;
    error?: string;
    children: ReactNode;
}) {
    return (
        <div className="grid gap-1 sm:grid-cols-[6rem_1fr] sm:items-start sm:gap-3">
            <label htmlFor={name} className="pt-1 text-muted">
                {label}:
            </label>
            <div className="flex flex-col gap-1">
                {children}
                {error && <p className="text-xs text-red-700">{error}</p>}
            </div>
        </div>
    );
}

export const inputClass = 'w-full max-w-md border border-stone-400 bg-white px-1.5 py-1 font-mono text-[13px]';

export const buttonClass =
    'w-fit cursor-pointer border border-stone-500 bg-stone-100 px-3 py-0.5 hover:bg-white disabled:opacity-50';
