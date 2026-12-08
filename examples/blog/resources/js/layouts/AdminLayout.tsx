import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function AdminLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { status } = page.flash;
    const user = page.props.auth?.user;

    return (
        <div className="min-h-screen bg-white">
            <header className="border-b border-stone-200 bg-stone-900 text-stone-100">
                <div className="mx-auto flex max-w-5xl items-center gap-6 px-6 py-3 text-sm">
                    <Link href="/admin/posts" className="font-semibold">
                        {page.props.name} admin
                    </Link>
                    <a href="/" target="_blank" rel="noreferrer" className="text-stone-400 hover:text-white">
                        View site ↗
                    </a>
                    <div className="ml-auto flex items-center gap-4">
                        {user && <span className="text-stone-400">{user.username}</span>}
                        <Link
                            as="button"
                            method="post"
                            href="/logout"
                            className="cursor-pointer text-stone-400 hover:text-white"
                        >
                            Log out
                        </Link>
                    </div>
                </div>
            </header>

            <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8">
                {typeof status === 'string' && (
                    <p
                        role="status"
                        className="rounded-md border border-teal-200 bg-teal-50 px-4 py-3 text-sm text-teal-900"
                    >
                        {status}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}
