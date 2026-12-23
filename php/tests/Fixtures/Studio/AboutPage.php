<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Page;
use Halogen\Schema\NavigationBadge;

/** @extends Page<AboutData> */
final class AboutPage extends Page implements HasNavigationBadge
{
    protected string $data = AboutData::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function subheading(): string
    {
        return 'What runs here';
    }

    public function table(): string
    {
        return RateSource::class;
    }

    public function navigationBadge(): NavigationBadge
    {
        return new NavigationBadge('beta');
    }

    public function headerWidgets(): array
    {
        return [ReleaseFigures::make()->visibleFor('change-settings')->eager()];
    }

    public function footerWidgets(): array
    {
        return [Team::class];
    }

    public function form(Columns $about): Form
    {
        return Form::make([TextInput::make($about->release)->default('2.0')]);
    }
}
