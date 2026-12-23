<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Models\Publication;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\ColorPicker;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Halogen\Tenancy\CurrentTenant;
use LogicException;

/**
 * The open title's name, tagline, logo and accent.
 *
 * @extends FormPage<PublicationProfileData>
 */
final class PublicationProfile extends FormPage
{
    protected string $data = PublicationProfileData::class;

    public function __construct(private readonly CurrentTenant $tenants) {}

    public function slug(): string
    {
        return 'publication';
    }

    public function title(): string
    {
        return __('Publication profile');
    }

    public function ability(): string
    {
        return 'update-publication';
    }

    public function form(Columns $publication): Form
    {
        return Form::make([
            TextInput::make($publication->name)->required()->maxLength(255),
            TextInput::make($publication->tagline)->maxLength(255)->helperText(__("The line under the title on the website's masthead.")),
            FileUpload::make($publication->logo)->image()->disk('public')->directory('publications')->maxSize(512),
            ColorPicker::make($publication->color)->label(__('Accent'))->helperText(__("The title's accent on the website.")),
        ]);
    }

    public function mount(): PublicationProfileData
    {
        $publication = $this->publication();

        return new PublicationProfileData($publication->name, $publication->tagline, $publication->logo, $publication->color);
    }

    public function submit(Input $data): Notification
    {
        $this->publication()->forceFill(['name' => $data->name, 'tagline' => $data->tagline, 'logo' => $data->logo, 'color' => $data->color])->save();

        return Notification::make(__('Publication saved.'))->status(Status::Success);
    }

    private function publication(): Publication
    {
        $publication = $this->tenants->get();

        return $publication instanceof Publication ? $publication : throw new LogicException('The profile is of the title of the URL.');
    }
}
