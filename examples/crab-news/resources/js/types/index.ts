export type User = {
    id: number;
    username: string;
};

export type Auth = { user: User | null };

export type SharedProps = {
    name: string;
    // Left out on edge-cached pages, which have no session...
    auth?: Auth;
};

export type Story = {
    id: number;
    title: string;
    url: string | null;
    text: string | null;
    author: string;
    age: string;
    created_at: string;
};

export type Paginated<T> = {
    data: T[];
    current_page: number;
    from: number | null;
    next_page_url: string | null;
};
