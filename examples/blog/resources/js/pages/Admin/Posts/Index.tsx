import { Form, Link } from '@inertiajs/react';

import Pagination from '../../../components/Pagination';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Paginated } from '../../../types';

type Row = {
    id: number;
    slug: string;
    title: string;
    published_on: string | null;
};

export default function Index({ posts, search }: { posts: Paginated<Row>; search: { q: string | null } }) {
    const path = search.q ? `/admin/posts?q=${encodeURIComponent(search.q)}` : '/admin/posts';

    return (
        <AdminLayout>
            <div className="flex items-end justify-between gap-4">
                <h1 className="text-2xl font-semibold text-stone-900">
                    Posts <span className="text-base font-normal text-stone-500 tabular-nums">({posts.total})</span>
                </h1>
                <Form action="/admin/posts" method="get" className="flex gap-2">
                    <input
                        name="q"
                        defaultValue={search.q ?? ''}
                        placeholder="Search titles"
                        aria-label="Search titles"
                        className="w-64 rounded-md border border-stone-300 px-3 py-1.5 text-sm"
                    />
                    <button
                        type="submit"
                        className="cursor-pointer rounded-md bg-stone-900 px-3 py-1.5 text-sm text-white"
                    >
                        Search
                    </button>
                </Form>
            </div>

            <table className="w-full text-left text-sm">
                <thead className="border-b border-stone-200 text-xs text-stone-500 uppercase">
                    <tr>
                        <th className="py-2 pr-4 font-medium">Title</th>
                        <th className="py-2 pr-4 font-medium">Published</th>
                        <th className="py-2 font-medium" />
                    </tr>
                </thead>
                <tbody className="divide-y divide-stone-100">
                    {posts.data.map((post) => (
                        <tr key={post.id}>
                            <td className="py-2 pr-4 text-stone-900">{post.title}</td>
                            <td className="py-2 pr-4 whitespace-nowrap text-stone-500">
                                {post.published_on ?? 'Draft'}
                            </td>
                            <td className="py-2 text-right">
                                <Link href={`/admin/posts/${post.id}/edit`} className="text-accent hover:underline">
                                    Edit
                                </Link>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>

            <Pagination page={posts} path={path} />
        </AdminLayout>
    );
}
