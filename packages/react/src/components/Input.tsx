import type { InputHTMLAttributes } from 'react';

export default function Input({ label, error, ...props }: InputHTMLAttributes<HTMLInputElement> & { label: string; error?: string }) {
    return (
        <label className="block">
            <span className="mb-1 block text-sm font-medium">{label}</span>
            <input {...props} className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm focus:border-indigo-500 focus:outline-none" />
            {error && <span className="mt-1 block text-sm text-red-600">{error}</span>}
        </label>
    );
}
