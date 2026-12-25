<?php

declare(strict_types=1);

use App\Admin\Items\BannerBlock;
use App\Admin\Items\ProductBlock;
use App\Admin\Items\TextBlock;
use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\Form;
use Halogen\Schema\Icon;

$category = new Columns(Category::class);

return [
    'forms/repeater/builder-1' => Form::make([
        // #region forms/repeater/builder-1
        Builder::make($category->page)->blocks([
            BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...)),
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ]),
        // #endregion forms/repeater/builder-1
    ]),
    'forms/repeater/builder-columns' => Form::make([
        // #region forms/repeater/builder-columns
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))->columns(2),
        ]),
        // #endregion forms/repeater/builder-columns
    ]),
    'forms/repeater/builder-labels' => Form::make([
        // #region forms/repeater/builder-labels
        Builder::make($category->page)->blocks([
            BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->icon(Icon::Image),
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...))->icon(Icon::Type),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))
                ->label('Featured product')
                ->icon(Icon::Package),
        ])->blockIcons(),
        // #endregion forms/repeater/builder-labels
    ]),
    'forms/repeater/builder-previews' => Form::make([
        // #region forms/repeater/builder-previews
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])->blockPreviews(),
        // #endregion forms/repeater/builder-previews
    ]),
    'forms/repeater/builder-groups' => Form::make([
        // #region forms/repeater/builder-groups
        Builder::make($category->page)->blocks([
            BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->group('Content'),
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...))->group('Content'),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...))->group('Catalog'),
        ]),
        // #endregion forms/repeater/builder-groups
    ]),
    'forms/repeater/builder-searchable' => Form::make([
        // #region forms/repeater/builder-searchable
        Builder::make($category->page)->blocks([
            BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...)),
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])->searchable(),
        // #endregion forms/repeater/builder-searchable
    ]),
    'forms/repeater/builder-counts' => Form::make([
        // #region forms/repeater/builder-counts
        Builder::make($category->page)->blocks([
            BuilderBlock::make('banner', BannerBlock::class, BannerBlock::fields(...))->maxItems(1),
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])
            ->minItems(1)
            ->maxItems(20),
        // #endregion forms/repeater/builder-counts
    ]),
    'forms/repeater/builder-processing' => Form::make([
        // #region forms/repeater/builder-processing
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])->maxItemsForProcessing(1_000),
        // #endregion forms/repeater/builder-processing
    ]),
    'forms/repeater/builder-adding' => Form::make([
        // #region forms/repeater/builder-adding
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])
            ->addActionLabel('Add a block')
            ->addBetween(),
        // #endregion forms/repeater/builder-adding
    ]),
    'forms/repeater/builder-actions' => Form::make([
        // #region forms/repeater/builder-actions
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])
            ->cloneable()
            ->reorderableWithButtons()
            ->requiresDeleteConfirmation(),
        // #endregion forms/repeater/builder-actions
    ]),
    'forms/repeater/builder-collapsed' => Form::make([
        // #region forms/repeater/builder-collapsed
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])->collapsed(),
        // #endregion forms/repeater/builder-collapsed
    ]),
    'forms/repeater/builder-fixed' => Form::make([
        // #region forms/repeater/builder-fixed
        Builder::make($category->page)->blocks([
            BuilderBlock::make('text', TextBlock::class, TextBlock::fields(...)),
            BuilderBlock::make('product', ProductBlock::class, ProductBlock::fields(...)),
        ])
            ->withoutAdding()
            ->withoutDeleting()
            ->withoutReordering(),
        // #endregion forms/repeater/builder-fixed
    ]),
];
