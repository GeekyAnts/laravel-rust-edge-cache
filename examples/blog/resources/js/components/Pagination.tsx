import { Link } from '@inertiajs/react';

import type { Paginated } from '../types';

export default function Pagination<T>({ page, path }: { page: Paginated<T>; path: string }) {
    if (page.last_page <= 1) {
        return null;
    }

    const href = (number: number) => {
        const url = new URL(path, 'http://localhost');
        url.searchParams.set('page', String(number));

        return url.pathname + url.search;
    };

    return (
        <nav className="flex items-center justify-between gap-4 text-sm text-stone-500" aria-label="Pagination">
            {page.prev_page_url ? (
                <Link href={href(page.current_page - 1)} className="hover:text-accent">
                    ← Newer
                </Link>
            ) : (
                <span />
            )}
            <span className="tabular-nums">
                Page {page.current_page} of {page.last_page}
            </span>
            {page.next_page_url ? (
                <Link href={href(page.current_page + 1)} className="hover:text-accent">
                    Older →
                </Link>
            ) : (
                <span />
            )}
        </nav>
    );
}
