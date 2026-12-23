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

/** @extends FormPage<PublicationData> */
final class PublicationProfile extends FormPage
{
    protected string $data = PublicationData::class;

    public function __construct(private readonly CurrentTenant $tenants) {}

    public function slug(): string
    {
        return 'masthead';
    }

    public function ability(): string
    {
        return 'run-publication';
    }

    public function form(Columns $publication): Form
    {
        return Form::make([TextInput::make($publication->name)->required()]);
    }

    public function mount(): PublicationData
    {
        $publication = $this->tenants->get();
        assert($publication instanceof Publication);

        return new PublicationData($publication->name, $publication->slug);
    }

    public function submit(Input $data): ?Notification
    {
        $this->tenants->get()?->forceFill(['name' => $data->name])->save();

        return null;
    }
}
