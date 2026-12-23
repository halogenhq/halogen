<?php

declare(strict_types=1);

namespace App\Write;

use App\Models\User;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\AiAccess;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\CurrentUser;

/** @extends FormPage<Byline> */
final class ProfilePage extends FormPage
{
    protected string $data = Byline::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function slug(): string
    {
        return 'profile';
    }

    public function title(): string
    {
        return __('Profile');
    }

    public function ability(): string
    {
        return 'view-portal';
    }

    public function form(Columns $byline): Form
    {
        return Form::make([
            TextInput::make($byline->name)->required()->maxLength(255)->helperText(__('Printed under your articles.')),
            AiAccess::make(),
        ]);
    }

    public function mount(): ?Byline
    {
        return $this->user === null ? null : new Byline($this->user->name);
    }

    public function submit(Input $data): Notification
    {
        $this->user?->forceFill(['name' => $data->name])->save();

        return Notification::make(__('Profile saved.'))->status(Status::Success);
    }
}
