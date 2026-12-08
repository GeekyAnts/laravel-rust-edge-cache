import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { Auth, SharedProps } from '../types';

export default function UserMenu() {
    const shared = usePage<SharedProps>().props.auth;
    const [fetched, setFetched] = useState<Auth>();
    const auth = shared ?? fetched;

    useEffect(() => {
        if (shared) return;

        const controller = new AbortController();

        fetch('/me', { headers: { Accept: 'application/json' }, signal: controller.signal })
            .then((response) => response.json() as Promise<Auth>)
            .then(setFetched)
            .catch(() => undefined);

        return () => controller.abort();
    }, [shared]);

    if (!auth) {
        return <span className="inline-block w-24" aria-hidden="true" />;
    }

    if (!auth.user) {
        return <Link href="/login">login</Link>;
    }

    return (
        <>
            <span>{auth.user.username}</span>
            <span aria-hidden="true">|</span>
            <Link as="button" method="post" href="/logout" className="cursor-pointer">
                logout
            </Link>
        </>
    );
}
