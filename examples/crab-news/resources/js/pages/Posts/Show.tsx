import { StoryMeta, StoryTitle } from '../../components/Story';
import AppLayout from '../../layouts/AppLayout';
import type { Story } from '../../types';

export default function Show({ post }: { post: Story }) {
    return (
        <AppLayout>
            <article className="flex max-w-3xl flex-col gap-4 pl-1">
                <header>
                    <StoryTitle story={post} heading />
                    <StoryMeta story={post} />
                </header>

                {post.text && <div className="leading-relaxed whitespace-pre-line">{post.text}</div>}
            </article>
        </AppLayout>
    );
}
