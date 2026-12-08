import { Form } from '@inertiajs/react';

import SiteLayout from '../../layouts/SiteLayout';

const inputClass = 'w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-sm';

export default function Login() {
    return (
        <SiteLayout>
            <section className="mx-auto flex max-w-sm flex-col gap-6">
                <h1 className="font-serif text-3xl text-stone-900">Admin login</h1>

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex flex-col gap-1.5">
                                <label htmlFor="username" className="text-sm font-medium">
                                    Username
                                </label>
                                <input
                                    id="username"
                                    name="username"
                                    autoComplete="username"
                                    required
                                    className={inputClass}
                                />
                                {errors.username && <p className="text-sm text-red-700">{errors.username}</p>}
                            </div>
                            <div className="flex flex-col gap-1.5">
                                <label htmlFor="password" className="text-sm font-medium">
                                    Password
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    className={inputClass}
                                />
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="cursor-pointer rounded-md bg-stone-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Log in
                            </button>
                            <p className="text-xs text-stone-500">
                                The seeded account is <code>admin</code> / <code>password</code>.
                            </p>
                        </>
                    )}
                </Form>
            </section>
        </SiteLayout>
    );
}
