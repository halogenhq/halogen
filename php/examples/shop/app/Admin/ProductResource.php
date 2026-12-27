<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Plugins\ReorderPoints;
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\CodeEditor;
use Halogen\Form\CustomField;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Derive;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Language;
use Halogen\Schema\TextSize;
use Halogen\Table\IconColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\UntranslatedFilter;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    // The letters and numbers of any alphabet, as the slug that follows the name writes them.
    private const string SLUG = '^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$';

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->slug)
                ->deriveFrom($product->name, Derive::Slug)
                ->required()
                ->maxLength(255)
                ->regex(self::SLUG)
                ->unique(),
            TextInput::make($product->summary)
                ->translatable()
                ->maxLength(160)
                ->columnSpanFull(),
            ToggleButtons::enum($product->status)
                ->colors(ProductStatus::colors())
                ->icons(ProductStatus::icons())
                ->default(ProductStatus::Draft)
                ->grouped(),
            Toggle::make($product->featured)->helperText("Shown on the store's home page."),
            TextInput::make($product->price)->prefix('$')->required()->minValue(0)->moneyMask(),
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
            TextInput::make($product->stock)->minValue(0)->default(0)->suffix('units'),
            // #region extending/build-a-plugin/reorder-point-field
            CustomField::related($product->input('reorder_below'), new ReorderPoints, 'StockAlertsReorderPoint')
                ->label('Reorder below')
                ->helperText("Units. Empty for the shop's threshold.")
                ->rules(['min:1'])
                ->visibleFor('create')
                ->disabledWhen(field($product->status)->eq(ProductStatus::Archived)),
            // #endregion extending/build-a-plugin/reorder-point-field
            TreeSelect::relationship($product->category->name, $product->category->parent_id)->label('Category')->required(),
            Select::belongsToMany($product->tags->name)->preload()->pivotData(['curated' => true]),
            TextInput::make($product->sale_price)->prefix('$')->nullable()->minValue(0),
            DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->label('Runs')->minutesStep(15),
            KeyValue::make($product->specifications)
                ->keyLabel('Specification')
                ->keyPlaceholder('Weight')
                ->valuePlaceholder('250 g')
                ->columnSpanFull(),
            CodeEditor::make($product->structured_data)
                ->label('Structured data')
                ->language(Language::Json)
                ->nullable()
                ->helperText('JSON-LD that the product page adds to its own.')
                ->columnSpanFull(),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name)->hiddenLabel()->size(TextSize::Lg)->weight(FontWeight::Semibold)->columnSpanFull(),
            // #region forms/translatable-fields/entry
            TextEntry::make($product->summary)
                ->translatable()
                ->placeholder('No summary')
                ->columnSpanFull(),
            // #endregion forms/translatable-fields/entry
            TextEntry::enum($product->status)->badge()->colors(ProductStatus::colors()),
            TextEntry::relationship($product->category->name)->label('Category'),
            TextEntry::make($product->sku)->label('SKU')->copyable(),
            TextEntry::make($product->price)->money('USD'),
            TextEntry::make($product->stock)->numeric()->suffix(' units'),
            TextEntry::loaded('reorder_below', (new ReorderPoints)->load(...))
                ->label('Reorder below')
                ->suffix(' units')
                ->placeholder("The shop's threshold")
                ->visibleFor('create'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
            // #region forms/translatable-fields/column
            TextColumn::make($product->summary)
                ->translatable()
                ->sortable()
                ->searchable()
                ->placeholder('No summary')
                ->toggleable(),
            // #endregion forms/translatable-fields/column
            TextColumn::make($product->sku)->label('SKU')->searchable()->toggleable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::make($product->stock)->numeric()->suffix(' units')->sortable(),
            TextColumn::loaded('reorder_below', (new ReorderPoints)->load(...))
                ->label('Reorder below')
                ->placeholder('Default')
                ->visibleFor('create'),
            TextColumn::enum($product->status)
                ->badge()
                ->colors(ProductStatus::colors())
                ->sortable(),
            IconColumn::boolean($product->featured),
        ])->filters([
            SelectFilter::enum($product->status),
            SelectFilter::relationship($product->category->name)->label('Category'),
            // #region forms/translatable-fields/filter
            UntranslatedFilter::make($product->summary)->label('Summary not translated into'),
            // #endregion forms/translatable-fields/filter
        ])->recordActions([ActionGroup::make([EditAction::make(), $this->variant(), DeleteAction::make()])]);
    }

    private function variant(): ReplicateAction
    {
        return ReplicateAction::make()
            ->label('Duplicate as a variant')
            ->mutateRecordDataUsing(fn (array $values, Product $product): array => [
                ...$values,
                'slug' => "{$product->slug}-variant",
                'sku' => "{$product->sku}-V",
                'status' => ProductStatus::Draft->value,
            ]);
    }

    /** AI clients read the catalog and edit a product, such as its reorder point. */
    public function ai(Columns $product): AiAccess
    {
        return AiAccess::read()->update();
    }
}
