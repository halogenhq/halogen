<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\Category;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    protected string $model = Category::class;

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required(),
            TextInput::make($category->slug)->required()->unique(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)]);
    }

    // #region integrations/resource-access/writes
    public function ai(Columns $category): AiAccess
    {
        return AiAccess::read()->create()->update();
    }
    // #endregion integrations/resource-access/writes
}
