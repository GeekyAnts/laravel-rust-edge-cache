import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function SiteLayout({ children }: { children: ReactNode }) {
    const { name } = usePage<SharedProps>().props;

    return (
        <div className="mx-auto flex min-h-screen max-w-2xl flex-col gap-12 px-6 py-12">
            <header className="flex items-baseline justify-between gap-4">
                <Link href="/" className="font-serif text-2xl font-semibold text-stone-900">
                    {name}
                </Link>
                <span className="text-sm text-stone-500">Cached at the edge</span>
            </header>

            <main className="flex-1">{children}</main>

            <footer className="flex justify-between gap-4 border-t border-stone-200 pt-6 text-xs text-stone-500">
                <span>
                    Served with{' '}
                    <a href="https://github.com/GeekyAnts/laravel-rust-edge-cache" className="underline">
                        laravel-rust-edge-cache
                    </a>
                </span>
                <a href="/admin/posts" className="underline">
                    Admin
                </a>
            </footer>
        </div>
    );
}
