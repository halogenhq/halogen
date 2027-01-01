<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Parcel> */
final class ParcelResource extends Resource
{
    protected string $model = Parcel::class;

    public function recordTitle(Columns $parcel): Column
    {
        return $parcel->title;
    }

    public function form(Columns $parcel): Form
    {
        return Receipt::form($parcel);
    }

    public function table(Columns $parcel): Table
    {
        return Table::make([TextColumn::make($parcel->title), Receipt::signature()->column()])->filters([Receipt::signature()->filter()]);
    }
}
