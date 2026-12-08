import { Link } from '@inertiajs/react';

import SiteLayout from '../../layouts/SiteLayout';

type Article = {
    slug: string;
    title: string;
    body: string;
    published_on: string;
};

export default function Show({ post }: { post: Article }) {
    return (
        <SiteLayout>
            <article className="flex flex-col gap-8">
                <header className="flex flex-col gap-3">
                    <Link href="/" className="text-sm text-stone-500 hover:text-accent">
                        ← All posts
                    </Link>
                    <h1 className="font-serif text-4xl leading-tight text-stone-900">{post.title}</h1>
                    <time className="text-xs tracking-wide text-stone-500 uppercase">{post.published_on}</time>
                </header>

                <div className="flex flex-col gap-5 font-serif text-lg leading-relaxed text-stone-700">
                    {post.body.split(/\n{2,}/).map((paragraph, index) => (
                        <p key={index}>{paragraph}</p>
                    ))}
                </div>
            </article>
        </SiteLayout>
    );
}
