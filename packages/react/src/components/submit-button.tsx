import { Button, type ButtonProps } from '@/components/patterns/button';

export { PendingLabel } from '@/components/patterns/button';

// While `pending` it is disabled but keeps focus, as UI SDK's Button asks of a form whose submit handler is async.
export function SubmitButton({ pending = false, ...props }: Omit<ButtonProps, 'type' | 'size'>) {
    return <Button type="submit" pending={pending} {...props} />;
}
