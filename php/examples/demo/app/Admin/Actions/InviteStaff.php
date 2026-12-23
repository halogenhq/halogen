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
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Halogen\Eloquent\Columns;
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
                    TextInput::make($invitee->email)->email()->required()->maxLength(255),
                    Select::enum($invitee->role)->required()->default(Role::Author),
                ])
                    ->columns(2)
                    ->itemLabel(fn (Columns $invitee) => $invitee->name)
                    ->addActionLabel(__('Add a colleague'))
                    ->minItems(1)
                    ->maxItems(10),
            ])
            ->requiresPasswordConfirmation();
    }

    public function handle(Input $input): ActionResult
    {
        $emails = array_map(fn (array $invitee): string => Str::lower($invitee['email']), $input->staff);
        $taken = User::query()->whereIn('email', $emails)->pluck('email')->all();
        $errors = [];
        foreach ($emails as $at => $email) {
            if (in_array($email, $taken, true) || array_search($email, $emails, true) !== $at) {
                $errors["staff.{$at}.email"] = __('This colleague already has an account.');
            }
        }
        if ($errors !== []) {
            throw ValidationException::withMessages($errors);
        }
        foreach ($input->staff as $at => $invitee) {
            $colleague = new User;
            $colleague->forceFill(['name' => $invitee['name'], 'email' => $emails[$at], 'role' => $invitee['role'], 'password' => Invitation::password()])->save();
            Invitation::send($colleague->refresh());
        }

        return ActionResult::success(Plural::of(count($emails), ':count colleague invited.', ':count colleagues invited.'));
    }
}
