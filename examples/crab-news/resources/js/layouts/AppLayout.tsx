import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import UserMenu from '../components/UserMenu';
import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen md:px-[7.5%] md:py-2">
            <div className="bg-paper">
                <header className="flex items-center gap-2 bg-brand px-1 py-0.5">
                    <Link href="/" aria-label={`${name} home`} className="text-base leading-none">
                        🦀
                    </Link>
                    <nav className="flex min-w-0 flex-1 items-center gap-1">
                        <Link href="/" className="font-bold">
                            {name}
                        </Link>
                        <span aria-hidden="true">|</span>
                        <Link href="/posts/create">submit</Link>
                    </nav>
                    <div className="flex items-center gap-1 pr-1">
                        <UserMenu />
                    </div>
                </header>

                <main className="px-2 py-3">{children}</main>

                <footer className="mx-2 border-t-2 border-brand py-4 text-center text-xs text-muted">
                    Built with Laravel Rust, Inertia and React.
                </footer>
            </div>
        </div>
    );
}
