import SiteLayout from '../layouts/SiteLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <SiteLayout>
            <div className="flex items-center gap-4 py-16 text-stone-500">
                <span className="border-r border-stone-300 pr-4 font-serif text-2xl text-stone-900">
                    {error.status}
                </span>
                <p>{error.message}</p>
            </div>
        </SiteLayout>
    );
}
