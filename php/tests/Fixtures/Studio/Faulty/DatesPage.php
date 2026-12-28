<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Tests\Fixtures\Studio\SettingsData;

/** @extends FormPage<ReleaseData> */
final class DatesPage extends FormPage
{
    protected string $data = ReleaseData::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $release): Form
    {
        return Form::make([TextInput::make($release->notes)]);
    }

    public function submit(SettingsData $settings): void {}

    /** @return list<string> */
    public function redirectUrl(ReleaseData $release): array
    {
        return [$release->notes];
    }
}
