<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Items\Invitee;
use App\Admin\Plural;
use App\Enums\Role;
use App\Models\User;
use App\Notifications\Invitation;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * Invites colleagues to the title that the admin works in, all of them or none.
 *
 * @extends PageAction<InviteStaffInput>
 */
final class InviteStaff extends PageAction
{
    private const int SIZE = 10;

    public function ability(): string
    {
        return 'invite-staff';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Invite staff'))
            ->pastLabel(__('Invited staff'))
            ->icon(Icon::UserPlus)
            ->slideOver()
            ->modalSubmitActionLabel(__('Send invitations'))
            ->schema(InviteStaffInput::class, fn (Columns $input): array => [
                Repeater::make($input->staff, Invitee::class, fn (Columns $invitee): array => [
                    TextInput::make($invitee->name)->required()->maxLength(255),
                    // A pasted list of addresses is longer than one.
                    TextInput::make($invitee->email)->email()->required()->rules(['max:255']),
                    Select::enum($invitee->role)->required()->default(Role::Author),
                ])
                    ->columns(2)
                    ->itemLabel(fn (Columns $invitee) => $invitee->name)
                    ->addActionLabel(__('Add a colleague'))
                    ->helperText(__('Paste several addresses into one field, and each gets a row of its own.'))
                    ->minItems(1)
                    ->maxItems(self::SIZE)
                    ->liveOnBlur()
                    ->afterStateUpdated(fn (FormState $state) => self::spreadAddresses($state, $input)),
            ])
            ->requiresPasswordConfirmation();
    }

    public function handle(InviteStaffInput $input): ActionResult
    {
        $emails = array_map(fn (array $invitee): string => Str::lower($invitee['email']), $input->staff);
        $taken = User::query()->whereIn('email', $emails)->pluck('email')->all();
        $errors = [];
        foreach ($emails as $at => $email) {
            if (in_array($email, $taken, true) || array_search($email, $emails, true) !== $at) {
                $errors["staff.{$at}.email"] = __('Already has an account');
            }
        }
        if ($errors !== []) {
            throw ValidationException::withMessages($errors);
        }
        foreach ($input->staff as $at => $invitee) {
            $colleague = new User;
            $colleague->forceFill(['name' => $invitee['name'], 'email' => $emails[$at], 'role' => $invitee['role']]);
            Invitation::send($colleague);
        }

        return ActionResult::success(Plural::of(count($emails), ':count colleague invited', ':count colleagues invited'));
    }

    /**
     * Gives each address of a list pasted from a mail, as in `Ana Lim <ana@example.com>, minh@example.com`, a row of its own,
     * in place of the blank ones. The last row keeps what there is no room for.
     *
     * @param  Columns<InviteStaffInput>  $input
     */
    private static function spreadAddresses(FormState $state, Columns $input): void
    {
        // A list is no address, so a row's own state reads it as null.
        $typed = $state->get($input->staff) ?? [];
        $pasted = collect($typed)->pluck('email')->first(fn (mixed $email): bool => is_string($email) && Str::contains($email, [',', ';', '<']));
        if (! is_string($pasted)) {
            return;
        }
        $state->removeItemsIn($input->staff, Invitee::class, function () use (&$typed): bool {
            $row = array_shift($typed);

            return blank($row['name'] ?? null) && blank($row['email'] ?? null);
        });
        $kept = $state->get($input->staff) ?? [];
        $addresses = preg_split('/[,;]/', $pasted, max(1, self::SIZE - count($kept) + 1), PREG_SPLIT_NO_EMPTY) ?: [];
        $first = array_shift($addresses) ?? '';
        $state->eachItemIn($input->staff, Invitee::class, function (FormState $row, Columns $invitee) use (&$kept, $pasted, $first): void {
            if ((array_shift($kept)['email'] ?? null) === $pasted) {
                self::fillRow($row, $invitee, $first);
            }
        });
        foreach ($addresses as $address) {
            $state->addItemIn($input->staff, Invitee::class, fn (FormState $row, Columns $invitee) => self::fillRow($row, $invitee, $address));
        }
    }

    /** @param Columns<Invitee> $invitee */
    private static function fillRow(FormState $row, Columns $invitee, string $address): void
    {
        $isNamed = preg_match('/^([^<,;]*)<([^<>]*)>$/', $address = trim($address), $parts) === 1;
        $row->set($invitee->email, $isNamed ? $parts[2] : $address);
        $name = $isNamed ? trim($parts[1], ' "') : '';
        if ($name !== '' && blank($row->get($invitee->name))) {
            $row->set($invitee->name, $name);
        }
    }
}
