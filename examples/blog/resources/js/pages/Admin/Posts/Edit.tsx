import { Form, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AdminLayout from '../../../layouts/AdminLayout';

type Editable = {
    id: number;
    slug: string;
    title: string;
    excerpt: string;
    body: string;
    published: boolean;
};

const inputClass = 'w-full rounded-md border border-stone-300 px-3 py-2 text-sm leading-relaxed';

export default function Edit({ post }: { post: Editable }) {
    return (
        <AdminLayout>
            <div className="flex items-center justify-between gap-4">
                <Link href="/admin/posts" className="text-sm text-stone-500 hover:text-stone-900">
                    ← Posts
                </Link>
                {post.published && (
                    <a
                        href={`/blog/${post.slug}`}
                        target="_blank"
                        rel="noreferrer"
                        className="text-sm text-accent hover:underline"
                    >
                        View on site ↗
                    </a>
                )}
            </div>

            <p className="rounded-md border border-stone-200 bg-stone-50 px-4 py-3 text-sm text-stone-600">
                Saving purges <code className="font-mono text-stone-900">post-{post.id}</code> from the CDN. Changing
                the title or excerpt also purges <code className="font-mono text-stone-900">posts</code>, the blog
                index. Every other post stays cached.
            </p>

            <Form
                action={`/admin/posts/${post.id}`}
                method="put"
                options={{ preserveScroll: true }}
                className="flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Title" name="title" error={errors.title}>
                            <input id="title" name="title" defaultValue={post.title} className={inputClass} />
                        </Field>
                        <Field label="Excerpt" name="excerpt" error={errors.excerpt}>
                            <textarea
                                id="excerpt"
                                name="excerpt"
                                defaultValue={post.excerpt}
                                rows={3}
                                className={inputClass}
                            />
                        </Field>
                        <Field label="Body" name="body" error={errors.body}>
                            <textarea id="body" name="body" defaultValue={post.body} rows={16} className={inputClass} />
                        </Field>
                        <div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="cursor-pointer rounded-md bg-stone-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Save
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </AdminLayout>
    );
}

function Field({ label, name, error, children }: { label: string; name: string; error?: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={name} className="text-sm font-medium text-stone-700">
                {label}
            </label>
            {children}
            {error && <p className="text-sm text-red-700">{error}</p>}
        </div>
    );
}
