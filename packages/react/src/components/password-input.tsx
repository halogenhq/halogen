import { EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ComponentProps } from 'react';
import { Input } from '@/components/ui/input';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = Pick<ComponentProps<'input'>, 'id' | 'name' | 'autoComplete' | 'required' | 'aria-invalid'>;

// A password that a user types on their profile, outside the page's own form.
export function PasswordInput(props: Props) {
    const { withoutRevealablePasswords } = usePanel();
    const t = useTranslator();
    const [revealed, setRevealed] = useState(false);
    if (withoutRevealablePasswords) return <Input type="password" {...props} />;
    return (
        <InputGroup>
            <InputGroupInput type={revealed ? 'text' : 'password'} {...props} />
            <InputGroupAddon align="inline-end">
                <InputGroupButton
                    size="icon-xs"
                    aria-label={t(revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show')}
                    aria-controls={props.id}
                    aria-pressed={revealed}
                    onClick={() => setRevealed((shown) => !shown)}
                >
                    {revealed ? <EyeOffIcon /> : <EyeIcon />}
                </InputGroupButton>
            </InputGroupAddon>
        </InputGroup>
    );
}
