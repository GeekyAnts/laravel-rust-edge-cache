import AppLayout from '../layouts/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <AppLayout>
            <div className="flex items-center gap-3 py-10 pl-1 text-muted">
                <span className="border-r border-muted/40 pr-3 font-bold text-ink">{error.status}</span>
                <p>{error.message}</p>
            </div>
        </AppLayout>
    );
}
