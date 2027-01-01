<?php

declare(strict_types=1);

namespace Tests\Releases;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;

/** @extends FormPage<ReleaseVersion> */
final class LatestPage extends FormPage
{
    protected string $data = ReleaseVersion::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function slug(): string
    {
        return 'latest';
    }

    public function form(Columns $release): Form
    {
        return Form::make([TextInput::make($release->version)->required()]);
    }

    public function mount(): ReleaseVersion
    {
        return new ReleaseVersion($this->latest()->version);
    }

    public function version(): string
    {
        return (string) $this->latest()->lock_version;
    }

    public function submit(ReleaseVersion $data): void
    {
        $latest = $this->latest();
        $latest->update(['version' => $data->version, 'lock_version' => $latest->lock_version + 1]);
    }

    private function latest(): Release
    {
        return Release::query()->lockForUpdate()->findOrFail(1);
    }
}
