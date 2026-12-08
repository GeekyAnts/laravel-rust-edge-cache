import { Form, Link } from '@inertiajs/react';

import Field, { buttonClass, inputClass } from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <section className="flex max-w-lg flex-col gap-4 pl-1">
                <h1 className="font-bold">Login</h1>

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="username" name="username" error={errors.username}>
                                <input
                                    id="username"
                                    name="username"
                                    autoComplete="username"
                                    required
                                    className={inputClass}
                                />
                            </Field>
                            <Field label="password" name="password" error={errors.password}>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    required
                                    className={inputClass}
                                />
                            </Field>
                            <div className="sm:pl-27">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    login
                                </button>
                            </div>
                        </>
                    )}
                </Form>

                <p className="text-muted">
                    No account yet?{' '}
                    <Link href="/register" className="underline">
                        Create one
                    </Link>
                    .
                </p>
            </section>
        </AppLayout>
    );
}
