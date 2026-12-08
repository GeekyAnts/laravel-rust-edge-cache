export type User = {
    id: number;
    username: string;
};

export type SharedProps = {
    name: string;
    // Left out on edge-cached pages, which have no session...
    auth?: { user: User | null };
};

export type Paginated<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
};
