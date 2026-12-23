<?php

declare(strict_types=1);

use App\Enums\ProductStatus;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Select;
use Halogen\Schema\Alignment;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\RecordActionsPosition;
use Halogen\Schema\RecordClick;
use Halogen\Schema\TableDensity;
use Halogen\Table\ColumnGroup;
use Halogen\Table\Panel;
use Halogen\Table\Split;
use Halogen\Table\Stack;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

// #region tables/layout/heading
$heading = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->heading('Stock count')->description('Compare each shelf with these numbers.');
// #endregion tables/layout/heading

// #region tables/layout/striped
$striped = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->striped();
// #endregion tables/layout/striped

// #region tables/layout/column-borders
$bordered = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->columnBorders();
// #endregion tables/layout/column-borders

// #region tables/layout/density
$roomy = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->density(TableDensity::Comfortable);
// #endregion tables/layout/density

// #region tables/layout/5
$lowStock = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->recordColorUsing(fn (Product $product): ?Color => $product->stock < 30 ? Color::Danger : null);
// #endregion tables/layout/5

// #region tables/layout/record-actions-position
$actionsFirst = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->recordActionsPosition(RecordActionsPosition::BeforeColumns);
// #endregion tables/layout/record-actions-position

// #region tables/layout/record-url
$toTheStore = Table::make([
    TextColumn::make($product->name),
])->recordUrlUsing(fn (Product $product): ?string => $product->status === ProductStatus::Active ? "/products/{$product->slug}" : null);
// #endregion tables/layout/record-url

// #region tables/layout/without-record-url
$withoutLinks = Table::make([
    TextColumn::make($product->name),
])->withoutRecordUrl();
// #endregion tables/layout/without-record-url

// #region tables/layout/record-click
$previewed = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->recordClick(RecordClick::Preview);
// #endregion tables/layout/record-click

// #region tables/layout/record-click-select
$selected = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->recordClick(RecordClick::Select);
// #endregion tables/layout/record-click-select

// #region tables/layout/expand
$expanded = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])
    ->expand(Infolist::make([TextEntry::make($order->notes)->label('Delivery note')]))
    ->expandSingle()
    ->recordClick(RecordClick::Expand);
// #endregion tables/layout/expand

// #region tables/layout/without-stacked-on-mobile
$rowsOnPhones = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
    TextColumn::make($product->stock),
])->withoutStackedOnMobile();
// #endregion tables/layout/without-stacked-on-mobile

// #region tables/layout/content-grid
$twoAcross = Table::make([
    TextColumn::make($product->name)->weight(FontWeight::Semibold),
    TextColumn::make($product->price)->money('USD'),
])->contentGrid(2);
// #endregion tables/layout/content-grid

// #region tables/layout/responsive-content-grid
$upToThree = Table::make([
    TextColumn::make($product->name)->weight(FontWeight::Semibold),
    TextColumn::make($product->price)->money('USD'),
])->contentGrid(['default' => 1, 'md' => 2, 'xl' => 3]);
// #endregion tables/layout/responsive-content-grid

// #region tables/layout/6
$readOnly = Table::make([
    TextColumn::make($product->name)->searchable(),
])->readOnlyFor('readCatalogOnly');
// #endregion tables/layout/6

// #region tables/layout/empty-state-1
$worded = Table::make([
    TextColumn::make($product->name),
])
    ->emptyStateHeading('No products in the catalog')
    ->emptyStateDescription('Products show here once an admin adds them.')
    ->emptyStateIcon(Icon::PackageOpen);
// #endregion tables/layout/empty-state-1

// #region tables/layout/empty-state-4
$drawn = Table::make([
    TextColumn::make($product->name),
])->emptyState('CatalogEmpty', ['guideUrl' => 'https://help.example.com/catalog']);
// #endregion tables/layout/empty-state-4

return [
    'tables/layout/heading' => $heading,
    'tables/layout/striped' => $striped,
    'tables/layout/column-borders' => $bordered,
    'tables/layout/density' => $roomy,
    'tables/layout/5' => $lowStock,
    'tables/layout/record-actions-position' => $actionsFirst,
    'tables/layout/3' => Table::make([
        // #region tables/layout/3
        ColumnGroup::make('Fulfilment', [
            TextColumn::make($order->shipping_country)->label('Ships to'),
            TextColumn::make($order->shipped_at)->dateTime()->placeholder('Not yet'),
        ]),
        // #endregion tables/layout/3
    ]),
    'tables/layout/column-group-alignment' => Table::make([
        // #region tables/layout/column-group-alignment
        ColumnGroup::make('Fulfilment and delivery', [
            TextColumn::make($order->shipping_country)->label('Ships to'),
            TextColumn::make($order->shipped_at)->date()->placeholder('Not yet'),
        ])->alignment(Alignment::Start)->wrapHeader(),
        // #endregion tables/layout/column-group-alignment
    ]),
    'tables/layout/4' => Table::make([
        // #region tables/layout/4
        TextColumn::make($order->number),
        TextColumn::make($order->status)->toggleable(),
        TextColumn::make($order->total)->money('USD')->toggleable(),
        // #endregion tables/layout/4
    ]),
    'tables/layout/record-url' => $toTheStore,
    'tables/layout/without-record-url' => $withoutLinks,
    'tables/layout/record-click' => $previewed,
    'tables/layout/record-click-select' => $selected,
    'tables/layout/expand' => $expanded,
    'tables/layout/without-stacked-on-mobile' => $rowsOnPhones,
    'tables/layout/split' => Table::make([
        // #region tables/layout/split
        Split::make([
            TextColumn::make($product->name)->weight(FontWeight::Semibold)->grow(),
            TextColumn::make($product->price)->money('USD'),
        ])->from(ContainerSize::Xs),
        // #endregion tables/layout/split
    ]),
    'tables/layout/stack' => Table::make([
        // #region tables/layout/stack
        Split::make([
            Stack::make([
                TextColumn::make($product->name)->weight(FontWeight::Semibold),
                TextColumn::make($product->sku)->label('SKU'),
            ]),
            Stack::make([
                TextColumn::make($product->price)->money('USD'),
                TextColumn::make($product->stock)->suffix(' units'),
            ])->alignment(Alignment::End),
        ]),
        // #endregion tables/layout/stack
    ]),
    'tables/layout/panel' => Table::make([
        // #region tables/layout/panel
        TextColumn::make($product->name)->weight(FontWeight::Semibold),
        Panel::make([
            TextColumn::make($product->sku)->label('SKU'),
            TextColumn::make($product->stock)->suffix(' units'),
        ])->collapsed(),
        // #endregion tables/layout/panel
    ]),
    'tables/layout/content-grid' => $twoAcross,
    'tables/layout/responsive-content-grid' => $upToThree,
    'tables/layout/6' => $readOnly,
    'tables/layout/empty-state-1' => $worded,
    'tables/layout/empty-state-4' => $drawn,
];
