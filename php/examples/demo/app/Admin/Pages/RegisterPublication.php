<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Models\Publication;
use App\Models\User;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\ReservedSlug;
use Illuminate\Container\Attributes\CurrentUser;
use Illuminate\Support\Facades\DB;

/**
 * Launches a title of the publisher, with the admin as its first member.
 *
 * @extends FormPage<NewPublication>
 */
final class RegisterPublication extends FormPage
{
    protected string $data = NewPublication::class;

    public function __construct(#[CurrentUser] private readonly ?User $user, private readonly CurrentTenant $tenants) {}

    public function slug(): string
    {
        return 'new';
    }

    public function title(): string
    {
        return __('Register publication');
    }

    public function submitLabel(): string
    {
        return __('Register publication');
    }

    public function ability(): string
    {
        return 'create-publication';
    }

    public function form(Columns $publication): Form
    {
        return Form::make([
            TextInput::make($publication->name)->required()->maxLength(255),
            TextInput::make($publication->slug)
                ->required()
                ->alphaDash()
                ->maxLength(255)
                ->uniqueIn((new Columns(Publication::class))->slug)
                ->rule(new ReservedSlug(__('The panel uses this address for a page of its own.'))),
            TextInput::make($publication->tagline)->maxLength(255)->helperText(__("The line under the title on the website's masthead.")),
        ]);
    }

    public function submit(Input $data): ?Notification
    {
        DB::transaction(function () use ($data): void {
            $publication = (new Publication)->forceFill(['name' => $data->name, 'slug' => $data->slug, 'tagline' => $data->tagline]);
            $publication->save();
            $publication->users()->attach($this->user);
        });

        return null;
    }

    public function redirectUrl(Input $data): string
    {
        return $this->tenants->url(Publication::query()->where('slug', $data->slug)->sole());
    }
}
