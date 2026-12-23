<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Tests\Fixtures\Studio\PurgeCache;
use Halogen\Tests\Fixtures\Studio\SiteCluster;

/** @extends FormPage<ReleaseData> */
final class ReleasePage extends FormPage
{
    protected string $data = ReleaseData::class;

    public function ability(): string
    {
        return 'open-releases';
    }

    public function submitAbility(): string
    {
        return 'release';
    }

    public function cluster(): string
    {
        return SiteCluster::class;
    }

    public function navigationGroup(): string
    {
        return 'Reports';
    }

    public function headerActions(): array
    {
        return [PurgeCache::class, PurgeCache::class];
    }

    public function form(Columns $release): Form
    {
        return Form::make([TextInput::make($release->version)->visibleFor('see-version'), TextInput::make($release->notes), FileUpload::make($release->cover)->disk('local'), FileEntry::make($release->cover)->disk('local')]);
    }

    public function submit(Input $data): ?Notification
    {
        return null;
    }
}
