import { Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import SiteLayout from '../../layouts/SiteLayout';
import type { Paginated } from '../../types';

type Summary = {
    slug: string;
    title: string;
    excerpt: string;
    published_on: string;
};

export default function Index({ posts }: { posts: Paginated<Summary> }) {
    return (
        <SiteLayout>
            <div className="flex flex-col gap-10">
                <p className="text-sm text-stone-500 tabular-nums">{posts.total.toLocaleString('en-US')} posts</p>

                <ol className="flex flex-col gap-10">
                    {posts.data.map((post) => (
                        <li key={post.slug}>
                            <article className="flex flex-col gap-2">
                                <time className="text-xs tracking-wide text-stone-500 uppercase">
                                    {post.published_on}
                                </time>
                                <h2 className="font-serif text-2xl leading-snug text-stone-900">
                                    <Link href={`/blog/${post.slug}`} className="hover:text-accent">
                                        {post.title}
                                    </Link>
                                </h2>
                                <p className="leading-relaxed text-stone-600">{post.excerpt}</p>
                            </article>
                        </li>
                    ))}
                </ol>

                <Pagination page={posts} path="/" />
            </div>
        </SiteLayout>
    );
}
