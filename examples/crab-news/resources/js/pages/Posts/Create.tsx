import { Form } from '@inertiajs/react';

import Field, { buttonClass, inputClass } from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <Form action="/posts" method="post" className="flex max-w-2xl flex-col gap-3 pl-1">
                {({ errors, processing }) => (
                    <>
                        <Field label="title" name="title" error={errors.title}>
                            <input id="title" name="title" maxLength={80} required className={inputClass} />
                        </Field>
                        <Field label="url" name="url" error={errors.url}>
                            <input id="url" name="url" type="url" className={inputClass} />
                        </Field>
                        <Field label="text" name="text" error={errors.text}>
                            <textarea id="text" name="text" rows={5} className={inputClass} />
                        </Field>
                        <div className="flex flex-col gap-3 sm:pl-27">
                            <button type="submit" disabled={processing} className={buttonClass}>
                                submit
                            </button>
                            <p className="text-xs text-muted">
                                Share a link, or leave the url empty to start a discussion. Any text shows at the top of
                                the story page.
                            </p>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
