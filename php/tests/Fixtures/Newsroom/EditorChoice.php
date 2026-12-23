<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\FormPage;
use Halogen\Notification;

/** @extends FormPage<PublicationData> */
abstract class EditorChoice extends FormPage
{
    protected string $data = PublicationData::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $publication): Form
    {
        return Form::make([Select::records($publication->slug, Editor::class, fn (Columns $editor) => $editor->name)->required()]);
    }

    public function mount(): PublicationData
    {
        return new PublicationData;
    }

    public function submit(Input $data): ?Notification
    {
        return Notification::make("Led by {$data->slug}");
    }
}
