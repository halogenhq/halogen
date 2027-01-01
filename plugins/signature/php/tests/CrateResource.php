<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Crate> */
final class CrateResource extends Resource
{
    protected string $model = Crate::class;

    public function recordTitle(Columns $crate): Column
    {
        return $crate->title;
    }

    public function form(Columns $crate): Form
    {
        return Receipt::form($crate);
    }

    public function table(Columns $crate): Table
    {
        return Table::make([TextColumn::make($crate->title), Receipt::signature()->column()])->filters([Receipt::signature()->filter()]);
    }
}
