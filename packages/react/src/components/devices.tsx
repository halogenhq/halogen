import type { Device, DevicesState, Translator } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { Form } from '@inertiajs/react';
import { MonitorIcon, SmartphoneIcon } from 'lucide-react';
import { useState } from 'react';
import { sectionId } from '@/components/fields/section';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Section } from '@/components/patterns/section';
import { SubmitButton } from '@/components/submit-button';
import { Badge } from '@/components/ui/badge';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Item, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle } from '@/components/ui/item';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// Where the user is logged in. A server that can't list the devices still logs the others out.
export function Devices({ state }: { state: DevicesState }) {
    const t = useTranslator();
    const { items, more, logoutUrl } = state;
    const title = t('auth.devices.title');

    return (
        <Section id={sectionId(title)} aside title={title} footer={logoutUrl && <LogOutOthers url={logoutUrl} />}>
            {items ? (
                <ItemGroup className="gap-4">
                    {items.map((device, index) => (
                        <DeviceRow key={index} device={device} />
                    ))}
                    {more && <p className="text-sm text-muted-foreground">{t('auth.devices.more', { count: more })}</p>}
                </ItemGroup>
            ) : (
                <p className="text-sm text-muted-foreground">{t('auth.devices.others')}</p>
            )}
        </Section>
    );
}

function DeviceRow({ device }: { device: Device }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const active = formatDate(device.lastActiveAt, { format: 'since', locale, timeZone });

    return (
        <Item role="listitem" className="items-start gap-3 border-0 p-0">
            <ItemMedia variant="icon" className="text-muted-foreground">
                {device.kind === 'mobile' ? <SmartphoneIcon aria-hidden /> : <MonitorIcon aria-hidden />}
            </ItemMedia>
            <ItemContent className="min-w-0">
                <ItemTitle className="flex-wrap">
                    {deviceName(t, device)}
                    {device.isCurrent && <Badge variant="outline">{t('auth.devices.current')}</Badge>}
                </ItemTitle>
                <ItemDescription className="wrap-anywhere">
                    <bdi>{device.ipAddress}</bdi>
                    {device.ipAddress && !device.isCurrent && ' · '}
                    {!device.isCurrent && active && (
                        <time dateTime={active.machine} title={active.full}>
                            {t('auth.devices.last_active', { time: active.text })}
                        </time>
                    )}
                </ItemDescription>
            </ItemContent>
        </Item>
    );
}

function deviceName(t: Translator, { browser, system }: Device): string {
    if (!browser && !system) return t('auth.devices.unknown');
    if (!system) return browser ?? '';
    return t('auth.devices.name', { browser: browser ?? t('auth.devices.unknown_browser'), system });
}

// The server takes the password with the request, since ending the other sessions hashes it again.
function LogOutOthers({ url }: { url: string }) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);

    return (
        <>
            <Button variant="outline" onClick={() => setOpen(true)}>
                {t('auth.devices.action')}
            </Button>
            <ResponsiveDialog open={open} onOpenChange={setOpen}>
                <ResponsiveDialogContent className="sm:max-w-sm!">
                    <DialogHeader className="pe-8">
                        <DialogTitle>{t('auth.devices.confirm.title')}</DialogTitle>
                        <DialogDescription>{t('auth.devices.confirm.description')}</DialogDescription>
                    </DialogHeader>
                    <Form
                        action={url}
                        method="delete"
                        options={{ preserveScroll: true }}
                        resetOnError
                        onSuccess={() => setOpen(false)}
                        noValidate
                        className="flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Field data-invalid={!!errors.password}>
                                    <FieldLabel htmlFor="devices-password">
                                        {t('auth.profile.password.fields.current_password')}
                                    </FieldLabel>
                                    <PasswordInput
                                        id="devices-password"
                                        name="password"
                                        autoComplete="current-password"
                                        required
                                        aria-invalid={!!errors.password}
                                    />
                                    <FieldError>{errors.password}</FieldError>
                                </Field>
                                <DialogFooter>
                                    <Button type="button" variant="outline" onClick={() => setOpen(false)}>
                                        {t('actions.cancel')}
                                    </Button>
                                    <SubmitButton pending={processing}>{t('auth.devices.action')}</SubmitButton>
                                </DialogFooter>
                            </>
                        )}
                    </Form>
                </ResponsiveDialogContent>
            </ResponsiveDialog>
        </>
    );
}
