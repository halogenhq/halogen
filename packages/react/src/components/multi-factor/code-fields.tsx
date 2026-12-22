import type { OneTimeCodeInput } from '@halogenhq/core';
import { resetLayoutProps, setLayoutProps } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { OneTimeCodeInputField } from '@/components/fields/one-time-code-input';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// `code` in the form, which phones and password managers fill, and which submits the form once the last digit is in.
export function CodeField({ length, error, disabled }: { length: number; error?: string; disabled: boolean }) {
    const t = useTranslator();
    const [code, setCode] = useState('');
    const component: OneTimeCodeInput = {
        name: 'code',
        label: t('auth.multi_factor.code'),
        required: true,
        length,
        submitOnCompletion: true,
        autofocus: true,
    };
    return (
        <OneTimeCodeInputField
            component={component}
            value={code}
            onChange={(value) => setCode(value == null ? '' : String(value))}
            id="mfa-code"
            error={error}
            disabled={disabled}
        />
    );
}

// Whether a challenge takes a recovery code in place of the factor's code, and its switch. While it does, the page's
// description asks for one in place of the factor's instruction.
export function useRecoveryCode(): [boolean, (recovery: boolean) => void] {
    const t = useTranslator();
    const [recovery, setRecovery] = useState(false);
    useEffect(() => {
        if (!recovery) return;
        setLayoutProps({ description: t('auth.multi_factor.challenge.recovery') });
        return () => resetLayoutProps();
    }, [recovery, t]);
    return [recovery, setRecovery];
}

export function RecoveryCodeField({ error, disabled }: { error?: string; disabled: boolean }) {
    const t = useTranslator();
    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor="mfa-recovery-code">{t('auth.multi_factor.recovery_code')}</FieldLabel>
            <Input
                id="mfa-recovery-code"
                name="recovery_code"
                autoComplete="off"
                spellCheck={false}
                autoFocus
                required
                disabled={disabled}
                aria-invalid={!!error}
                className={cn('font-mono', fieldSurface)}
            />
            <FieldError>{error}</FieldError>
        </Field>
    );
}
