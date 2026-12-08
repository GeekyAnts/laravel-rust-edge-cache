import { Form, Link } from '@inertiajs/react';

import Field, { buttonClass, inputClass } from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Register() {
    return (
        <AppLayout>
            <section className="flex max-w-lg flex-col gap-4 pl-1">
                <h1 className="font-bold">Create account</h1>

                <Form action="/register" method="post" resetOnError={['password']} className="flex flex-col gap-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="username" name="username" error={errors.username}>
                                <input
                                    id="username"
                                    name="username"
                                    autoComplete="username"
                                    minLength={2}
                                    maxLength={15}
                                    required
                                    className={inputClass}
                                />
                            </Field>
                            <Field label="password" name="password" error={errors.password}>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    minLength={8}
                                    required
                                    className={inputClass}
                                />
                            </Field>
                            <div className="flex flex-col gap-2 sm:pl-27">
                                <button type="submit" disabled={processing} className={buttonClass}>
                                    create account
                                </button>
                                <p className="text-xs text-muted">
                                    2 to 15 letters, numbers, dashes or underscores. At least 8 characters for the
                                    password.
                                </p>
                            </div>
                        </>
                    )}
                </Form>

                <p className="text-muted">
                    Already have an account?{' '}
                    <Link href="/login" className="underline">
                        Log in
                    </Link>
                    .
                </p>
            </section>
        </AppLayout>
    );
}
