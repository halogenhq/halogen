<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Models\Place;

/** @extends \Halogen\Resource<Place> */
final class PlaceResource extends Resource
{
    /** @var (Closure(Column<Place, string>): Select)|null */
    public static ?Closure $select = null;

    protected string $model = Place::class;

    public function form(Columns $place): Form
    {
        return Form::make([self::$select === null ? Select::country($place->code) : (self::$select)($place->code)]);
    }

    public function table(Columns $place): Table
    {
        return Table::make([]);
    }
}
