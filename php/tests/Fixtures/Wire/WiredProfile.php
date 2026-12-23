<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\AiAccess;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Illuminate\Container\Attributes\CurrentUser;

/** @extends FormPage<WiredProfileData> */
final class WiredProfile extends FormPage
{
    protected string $data = WiredProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?Editor $user) {}

    public function slug(): string
    {
        return 'profile';
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $profile): Form
    {
        return Form::make([
            TextInput::make($profile->name)->required(),
            Section::make('Access')->schema([AiAccess::make()->columnSpanFull()]),
        ]);
    }

    public function mount(): ?WiredProfileData
    {
        return $this->user === null ? null : new WiredProfileData($this->user->name);
    }

    public function submit(Input $data): ?Notification
    {
        return null;
    }
}
