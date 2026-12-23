<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\SearchMode;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$order = new Columns(Order::class);

// #region tables/search/2
$phrases = Table::make([
    TextColumn::make($order->notes)->searchable(),
])->withoutSplitSearchTerms();
// #endregion tables/search/2

// #region tables/searching/extra-fields
$extraFields = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->shipping_country]);
// #endregion tables/searching/extra-fields

// #region tables/search/7
$byCustomer = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchable([$order->id, $order->customer->email]);
// #endregion tables/search/7

// #region tables/search/3
$worded = Table::make([
    TextColumn::make($order->number)->searchable(),
    TextColumn::make($order->notes)->searchable(),
])->searchPlaceholder('Search by order number or note');
// #endregion tables/search/3

// #region tables/searching/debounce
$quick = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchDebounce(250);
// #endregion tables/searching/debounce

// #region tables/searching/on-blur
$onceTyped = Table::make([
    TextColumn::make($order->number)->searchable(),
])->searchOnBlur();
// #endregion tables/searching/on-blur

// #region tables/search/8
$byPart = Table::make([
    TextColumn::make($customer->email)->searchable(),
])->searchMode(SearchMode::Trigram);
// #endregion tables/search/8

// #region tables/search/10
$byWord = Table::make([TextColumn::make($product->name)])
    ->searchable([$product->name, $product->sku])
    ->searchMode(SearchMode::FullText)
    ->searchLanguage('english');
// #endregion tables/search/10

// #region tables/search/stored-vector
$byStoredWords = Table::make([TextColumn::make($product->name)])
    ->searchable([$product->name, $product->description])
    ->searchMode(SearchMode::FullText)
    ->searchLanguage('english')
    ->searchVector($product->search_vector);
// #endregion tables/search/stored-vector

// #region tables/search/13
$byNumber = Table::make([TextColumn::make($order->number)])
    ->searchable([$order->number, $order->notes])
    ->searchPlaceholder('Search by order number or note')
    ->searchUsing(fn (Builder $query, string $search) => $query
        ->where('number', $search)
        ->orWhereLike('notes', "%{$search}%"));
// #endregion tables/search/13

return [
    'tables/search/1' => Table::make([
        // #region tables/search/1
        TextColumn::make($order->number)->searchable(),
        TextColumn::relationship($order->customer->name)->label('Customer')->searchable(),
        TextColumn::make($order->total)->money('USD'),
        // #endregion tables/search/1
    ]),
    'tables/search/2' => $phrases,
    'tables/searching/extra-fields' => $extraFields,
    'tables/search/7' => $byCustomer,
    'tables/search/3' => $worded,
    'tables/searching/debounce' => $quick,
    'tables/searching/on-blur' => $onceTyped,
    'tables/search/8' => $byPart,
    'tables/search/10' => $byWord,
    'tables/search/stored-vector' => $byStoredWords,
    'tables/search/13' => $byNumber,
    'tables/search/6' => Table::make([
        // #region tables/search/6
        TextColumn::make($customer->email)->searchableIndividually()->withoutListSearch(),
        TextColumn::make($customer->phone)->searchableIndividually(),
        // #endregion tables/search/6
    ]),
    'tables/search/5' => Table::make([
        // #region tables/search/5
        TextColumn::make($product->sku)->searchable()->withoutSearchFolding(),
        // #endregion tables/search/5
    ]),
];
