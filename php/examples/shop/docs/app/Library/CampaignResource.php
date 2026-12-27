<?php

declare(strict_types=1);

namespace Docs\Library;

use App\Models\Asset;
use App\Models\Campaign;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Campaign> */
final class CampaignResource extends Resource
{
    public function recordTitle(Columns $campaign): Column
    {
        return $campaign->name;
    }

    // #region resources/file-library/choose
    public function form(Columns $campaign): Form
    {
        return Form::make([
            TextInput::make($campaign->name)->required()->maxLength(255),
            Select::relationship($campaign->picture->title)
                ->label('Picture')
                ->required()
                ->searchable()
                ->optionImageUsing(fn (Asset $asset): string => "/storage/{$asset->file}")
                ->tableSelect()
                ->createOptionForm(),
        ]);
    }
    // #endregion resources/file-library/choose

    public function table(Columns $campaign): Table
    {
        return Table::make([TextColumn::make($campaign->name)]);
    }
}
