<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Models\User;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * The editors keep a colleague's address and working hours current here, without the profile's role, password and beats.
 *
 * @extends RecordFormPage<User, Contact>
 */
final class ContactDetailsPage extends RecordFormPage
{
    protected string $data = Contact::class;

    public function title(): string
    {
        return __('Contact details');
    }

    public function navigationIcon(): Icon
    {
        return Icon::Mail;
    }

    public function form(Columns $contact): Form
    {
        $staff = new Columns(User::class);

        return Form::make([
            TextInput::make($contact->email)
                ->email()
                ->required()
                ->maxLength(255)
                ->uniqueIn($staff->email)
                ->validationMessage(RuleKind::Unique, __('A colleague already has this address.')),
            Select::timeZone($contact->timezone)
                ->label(__('Time zone'))
                ->nullable()
                ->placeholder(__("Hanoi, the newsroom's"))
                ->helperText(__('The panel shows them times in this zone.')),
        ]);
    }

    public function mount(Model $member): Input
    {
        return new Contact($member->email, $member->timezone);
    }

    public function submit(Model $member, Input $contact): ?Notification
    {
        $member->forceFill(['email' => $contact->email, 'timezone' => $contact->timezone])->saveOrFail();

        return null;
    }
}
