<?php

declare(strict_types=1);

namespace Tests\Releases;

use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Release> */
final class ReleaseResource extends Resource
{
    protected string $model = Release::class;

    public function version(Columns $release): Column
    {
        return $release->lock_version;
    }

    public function form(Columns $release): Form
    {
        return Form::make([
            TextInput::make($release->name)->required(),
            TextInput::make($release->version)->required(),
        ]);
    }

    public function infolist(Columns $release): Infolist
    {
        return Infolist::make([TextEntry::make($release->version)]);
    }

    public function table(Columns $release): Table
    {
        return Table::make([TextColumn::make($release->name), TextColumn::make($release->version)]);
    }

    public function editHeaderActions(Columns $release): array
    {
        return [Tag::class];
    }

    public function api(Columns $release): ApiAccess
    {
        return ApiAccess::read()->update();
    }
}
