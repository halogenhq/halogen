<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Models\Meetup;

/** @extends \Halogen\Resource<Meetup> */
final class AskedResource extends Resource
{
    protected string $model = Meetup::class;

    /** @param Closure(TextInput): TextInput $configure */
    public function __construct(private readonly Closure $configure) {}

    public function form(Columns $meetup): Form
    {
        return Form::make([($this->configure)(TextInput::make($meetup->phone))]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([]);
    }
}
