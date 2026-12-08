import { Link } from '@inertiajs/react';

import { StoryMeta, StoryTitle } from '../../components/Story';
import AppLayout from '../../layouts/AppLayout';
import type { Paginated, Story } from '../../types';

export default function Index({ posts }: { posts: Paginated<Story> }) {
    const first = posts.from ?? 1;

    return (
        <AppLayout>
            {posts.data.length === 0 ? (
                <p className="text-muted">
                    No stories yet.{' '}
                    <Link href="/posts/create" className="underline">
                        Submit the first one
                    </Link>
                    .
                </p>
            ) : (
                <ol className="flex flex-col gap-2">
                    {posts.data.map((story, index) => (
                        <li key={story.id} className="flex gap-1.5">
                            <span className="w-7 shrink-0 text-right text-muted tabular-nums">{first + index}.</span>
                            <div className="min-w-0">
                                <StoryTitle story={story} />
                                <StoryMeta story={story} />
                            </div>
                        </li>
                    ))}
                </ol>
            )}

            {posts.next_page_url && (
                <Link href={`/?page=${posts.current_page + 1}`} className="mt-4 ml-8.5 inline-block text-muted">
                    More
                </Link>
            )}
        </AppLayout>
    );
}
