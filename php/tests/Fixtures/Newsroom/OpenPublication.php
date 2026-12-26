<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\ReservedSlug;
use Illuminate\Support\Facades\Auth;

/** @extends FormPage<PublicationData> */
final class OpenPublication extends FormPage
{
    protected string $data = PublicationData::class;

    public function __construct(private readonly CurrentTenant $tenants) {}

    public function slug(): string
    {
        return 'new';
    }

    public function ability(): string
    {
        return 'open-publication';
    }

    public function form(Columns $publication): Form
    {
        return Form::make([
            TextInput::make($publication->name)->required(),
            TextInput::make($publication->slug)->required()->rules([new ReservedSlug]),
        ]);
    }

    public function submit(Input $data): ?Notification
    {
        $publication = Publication::query()->forceCreate(['name' => $data->name, 'slug' => $data->slug]);
        $user = Auth::user();
        assert($user instanceof Editor);
        $user->publications()->attach($publication);

        return null;
    }

    public function redirectUrl(Input $data): string
    {
        return $this->tenants->url(Publication::query()->where('slug', $data->slug)->sole());
    }
}
