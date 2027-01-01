<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Closure;
use Halogen\Action\ExportBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Export\Csv;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Export\Format;
use Halogen\Export\Xlsx;
use Halogen\Form\DatePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\DeadlockException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @extends \Halogen\Resource<Order> */
class OrderResource extends Resource
{
    /** @var (Closure(Columns<Order>): Table)|null */
    public static ?Closure $table = null;

    protected string $model = Order::class;

    /** @var non-empty-list<Format>|null */
    public static ?array $formats = null;

    public static int $maxRows = 50_000;

    public static int $maxBytes = 1_000_000;

    /** The reader whose order meets a deadlock at each try. */
    public static ?string $fails = null;

    public static bool $hidesPacker = false;

    public function tenantOwnershipRelationship(Columns $order): Relation
    {
        return $order->publication;
    }

    public function recordTitle(Columns $order): Column
    {
        return $order->reference;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->reference)->required()->maxLength(40)->unique()->dehydrateStateUsing(fn (string $reference): string => Str::upper($reference)),
            TextInput::make($order->email)->email()->required(),
            Select::enum($order->status)->default(OrderStatus::Open),
            TextInput::make($order->total)->integer()->default(0),
            TextInput::make($order->cost)->integer()->nullable()->visibleFor('viewCosts'),
            Select::relationship($order->packer->name),
            DatePicker::make($order->sent_on),
            Toggle::make($order->is_gift),
            TagsInput::make($order->tags),
            TextInput::make($order->note)->nullable(),
            DateTimePicker::make($order->paid_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return self::$table !== null ? (self::$table)($order) : Table::make([
            TextColumn::make($order->reference)->sortable()->searchable(),
            TextColumn::make($order->email)->searchable()->copyable(),
            TextColumn::make($order->status)->labels(['open' => 'To pack', 'sent' => 'On its way']),
            TextColumn::make($order->total)->money('EUR')->sortable(),
            TextColumn::make($order->weight)->numeric(decimalPlaces: 1)->suffix(' kg'),
            TextColumn::make($order->cost)->visibleFor('viewCosts'),
            TextColumn::relationship($order->packer->name)->sortable(),
            TextColumn::make($order->sent_on)->date(),
            TextColumn::make($order->paid_at)->dateTime(),
            TextColumn::make($order->note)->toggleableHiddenByDefault(),
        ])->filters([SelectFilter::enum($order->status)])->defaultSort($order->reference)->toolbarActions([ExportBulkAction::make(), Pack::class, PackTogether::class])->recordActions([Weigh::class]);
    }

    public function indexHeaderActions(): array
    {
        return [CountStock::class];
    }

    public function export(Columns $order): Exporter
    {
        return Exporter::make([
            ExportColumn::make($order->email)->stateUsing(fn (Order $order, ExportOptions $options): string => $options->mask ? Str::mask($order->email, '*', 1) : $order->email),
            ExportColumn::make($order->tags)->label('Labels')->separator(' | ')->formatUsing(fn (string $tag): string => "#{$tag}"),
            ExportColumn::make($order->is_gift),
            ExportColumn::computed('formula', fn (Order $order): string => "=1+{$order->id}")->withoutFormulaInjectionProtection(),
        ])->formats(...self::$formats ?? [new Csv, new Xlsx])->maxRows(self::$maxRows)->options(ExportOptions::class, fn (Columns $options): array => [
            Toggle::make($options->mask)->label('Mask addresses'),
        ]);
    }

    public function import(Columns $order): Importer
    {
        $packer = ImportColumn::relationship($order->packer->name)->label('Packed by')->fallback('Nobody');

        return Importer::make([
            ImportColumn::make($order->reference)->requiredMapping()->guess('Order no.')->example('F-1'),
            ImportColumn::make($order->email)->requiredMapping()->example('ann@example.com'),
            ImportColumn::make($order->total)->castUsing(fn (string $total): string => str_replace(' ', '', $total)),
            ImportColumn::make($order->cost)->sensitive(),
            self::$hidesPacker ? $packer->sensitive() : $packer,
            ImportColumn::make($order->sent_on),
            ImportColumn::make($order->tags),
            ImportColumn::make($order->note)->ignoreBlankState(),
            ImportColumn::make($order->status)->ignoreBlankState(),
            ImportColumn::make($order->paid_at),
        ])->resolveRecord($order->reference)->chunkSize(2)->maxRows(6)->maxBytes(self::$maxBytes)
            ->fillOnCreate($order->status, OrderStatus::Open)
            ->fillOnCreateUsing($order->is_gift, fn (ImportOptions $options) => $options->gifts)
            ->options(ImportOptions::class, fn (Columns $options): array => [Toggle::make($options->gifts)->label('All of them are gifts')]);
    }

    public function beforeCreate(Model $record): void
    {
        if (self::$fails !== null && $record->email === self::$fails) {
            throw new DeadlockException('Two packers wait for each other.');
        }
    }
}
