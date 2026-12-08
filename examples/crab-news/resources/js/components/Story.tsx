import { Link } from '@inertiajs/react';

import type { Story } from '../types';
import TimeAgo from './TimeAgo';

export function StoryTitle({ story, heading = false }: { story: Story; heading?: boolean }) {
    const Tag = heading ? 'h1' : 'span';
    const domain = story.url ? hostname(story.url) : null;

    return (
        <Tag className="text-[1.1em] leading-snug">
            {story.url ? (
                <a href={story.url} rel="ugc nofollow" className="text-ink visited:text-muted">
                    {story.title}
                </a>
            ) : (
                <Link href={`/posts/${story.id}`} className="text-ink visited:text-muted">
                    {story.title}
                </Link>
            )}
            {domain && <span className="ml-1 text-xs text-muted">({domain})</span>}
        </Tag>
    );
}

export function StoryMeta({ story }: { story: Story }) {
    return (
        <p className="text-xs text-muted">
            by {story.author}{' '}
            <Link href={`/posts/${story.id}`} className="hover:underline">
                <TimeAgo date={story.created_at} label={story.age} />
            </Link>
        </p>
    );
}

function hostname(url: string) {
    try {
        return new URL(url).hostname.replace(/^www\./, '');
    } catch {
        return null;
    }
}
