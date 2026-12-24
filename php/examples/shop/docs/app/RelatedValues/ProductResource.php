<?php

declare(strict_types=1);

namespace Docs\RelatedValues;

use App\Admin\Plugins\ReorderPoints;
use App\Models\Product;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CustomEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\RelatedValues\FileRules;
use Halogen\Resource;
use Halogen\Table\CustomColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            CustomField::related($product->input('tag_slugs'), new TagSlugs(limit: 5), 'TagPicker'),
            // #region extending/custom-components/related-upload-field
            CustomField::related($product->input('certificates'), new Certificates, 'CertificatesInput')
                ->uploads(FileRules::make()->acceptedFileTypes('application/pdf')->maxSize(5_120)),
            // #endregion extending/custom-components/related-upload-field
        ]);
    }

    // #region extending/custom-components/related-custom-columns
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            CustomColumn::loaded('reorder_below', 'ReorderMark', (new ReorderPoints)->load(...))
                ->visibleFor('create'),
        ])->recordActions([ReplicateAction::make()]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            CustomEntry::loaded('reorder_below', 'ReorderMarkEntry', (new ReorderPoints)->load(...))
                ->visibleFor('create'),
        ]);
    }
    // #endregion extending/custom-components/related-custom-columns

    public function import(Columns $product): Importer
    {
        return Importer::make([
            ImportColumn::make($product->name)->requiredMapping(),
            ImportColumn::make($product->input('tag_slugs'))->label('Tags')->example('new, sale'),
        ])->resolveRecord($product->name)->updateOnly();
    }
}
