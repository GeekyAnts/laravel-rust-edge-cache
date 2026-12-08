import { useSyncExternalStore } from 'react';

const format = new Intl.RelativeTimeFormat('en', { numeric: 'always' });

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 31_536_000],
    ['month', 2_592_000],
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
];

/**
 * Shows the server's label during SSR and hydration, then the browser's own clock, so cached HTML
 * never shows a stale "2 minutes ago" for long.
 */
export default function TimeAgo({ date, label }: { date: string; label: string }) {
    const now = useSyncExternalStore(subscribe, currentMinute, () => null);

    return <time dateTime={date}>{now === null ? label : relative(date, now)}</time>;
}

function subscribe(onTick: () => void) {
    const timer = setInterval(onTick, 60_000);

    return () => clearInterval(timer);
}

function currentMinute() {
    return Math.floor(Date.now() / 60_000) * 60_000;
}

function relative(date: string, now: number) {
    const seconds = Math.max(0, (now - Date.parse(date)) / 1000);

    for (const [unit, size] of units) {
        if (seconds >= size) return format.format(-Math.floor(seconds / size), unit);
    }

    return 'just now';
}
