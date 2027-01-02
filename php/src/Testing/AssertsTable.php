<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\RecordAbility;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use PHPUnit\Framework\Assert;

/** What a test asserts of a table and its records, on a list and in a relation manager alike. */
trait AssertsTable
{
    /** @return array<mixed> The props that the table reads. */
    abstract protected function table(): array;

    abstract protected function describe(): string;

    public function assertCanSeeTableRecords(Model|int|string ...$records): self
    {
        $missing = array_diff(WireNames::keys($records), $this->recordKeys());
        Assert::assertSame([], array_values($missing), $this->told('should list the records '.implode(', ', $missing).' and lists '.$this->listed($this->recordKeys())));

        return $this;
    }

    public function assertCanNotSeeTableRecords(Model|int|string ...$records): self
    {
        $shown = array_intersect(WireNames::keys($records), $this->recordKeys());
        Assert::assertSame([], array_values($shown), $this->told('should leave out the records '.implode(', ', $shown)));

        return $this;
    }

    /** All that the query matches, or those of the page where the table counts no total. */
    public function assertCountTableRecords(int $count): self
    {
        Assert::assertSame($count, Arr::get($this->table(), 'records.total') ?? count($this->recordKeys()), $this->told("should have {$count} records"));

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public function assertTableColumnExists(Column|RelatedColumn|string $column): self
    {
        return $this->assertHolds('column', WireNames::column($column), $this->names('resource.table.columns'));
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public function assertTableColumnDoesNotExist(Column|RelatedColumn|string $column): self
    {
        return $this->assertLacks('column', WireNames::column($column), $this->names('resource.table.columns'));
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $filter */
    public function assertTableFilterExists(Column|RelatedColumn|string $filter): self
    {
        return $this->assertHolds('filter', WireNames::column($filter), $this->names('resource.table.filters'));
    }

    /**
     * What the row holds for the column, as the page reads it.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $column
     */
    public function assertTableColumnState(Column|RelatedColumn|string $column, mixed $state, Model|int|string $record): self
    {
        $name = WireNames::column($column);
        Assert::assertEquals($state, $this->record($record)[$name] ?? null, $this->told('should show another value in the column ['.$name.'] of the record '.WireNames::key($record)));

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public function assertCellEnabled(Column|RelatedColumn|string $column, Model|int|string $record): self
    {
        Assert::assertFalse($this->cell($column, $record)['disabled'] ?? false, $this->told('should let the user edit the cell ['.WireNames::column($column).'] of the record '.WireNames::key($record)));

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public function assertCellDisabled(Column|RelatedColumn|string $column, Model|int|string $record): self
    {
        Assert::assertTrue($this->cell($column, $record)['disabled'] ?? false, $this->told('should disable the cell ['.WireNames::column($column).'] of the record '.WireNames::key($record)));

        return $this;
    }

    /**
     * What the cell shows for its value, as a select over related records does.
     *
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $column
     */
    public function assertCellLabel(Column|RelatedColumn|string $column, string $label, Model|int|string $record): self
    {
        Assert::assertSame($label, $this->cell($column, $record)['label'] ?? null, $this->told('should show another label in the cell ['.WireNames::column($column).'] of the record '.WireNames::key($record)));

        return $this;
    }

    public function assertRecordAllowed(RecordAbility $ability, Model|int|string $record): self
    {
        return $this->assertHolds('ability', $ability->value, $this->allowed('can', $record));
    }

    public function assertRecordForbidden(RecordAbility $ability, Model|int|string $record): self
    {
        return $this->assertLacks('ability', $ability->value, $this->allowed('can', $record));
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertRecordActionVisible(UrlAction|string $action, Model|int|string $record): self
    {
        return $this->assertHolds('action', WireNames::action($action), array_keys($this->recordActions($record)));
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertRecordActionHidden(UrlAction|string $action, Model|int|string $record): self
    {
        return $this->assertLacks('action', $this->declared($action), array_keys($this->recordActions($record)));
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertRecordActionDisabled(UrlAction|string $action, Model|int|string $record, ?string $tooltip = null): self
    {
        $state = $this->recordAction($action, $record);
        Assert::assertTrue($state['disabled'] ?? false, $this->told('should disable the action ['.WireNames::action($action).'] of the record '.WireNames::key($record)));
        if ($tooltip !== null) {
            Assert::assertSame($tooltip, $state['tooltip'] ?? null);
        }

        return $this;
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertRecordActionEnabled(UrlAction|string $action, Model|int|string $record): self
    {
        Assert::assertFalse($this->recordAction($action, $record)['disabled'] ?? false, $this->told('should enable the action ['.WireNames::action($action).'] of the record '.WireNames::key($record)));

        return $this;
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertRecordActionHasUrl(UrlAction|string $action, string $url, Model|int|string $record): self
    {
        Assert::assertSame($url, $this->recordAction($action, $record)['url'] ?? null);

        return $this;
    }

    /** @param class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertBulkActionVisible(string $action): self
    {
        return $this->assertHolds('bulk action', WireNames::action($action), $this->names('resource.table.toolbarActions'));
    }

    /** @param class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertBulkActionHidden(string $action): self
    {
        return $this->assertLacks('bulk action', $this->declared($action), $this->names('resource.table.toolbarActions'));
    }

    /** @param class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertBulkActionAllowed(string $action, Model|int|string $record): self
    {
        return $this->assertHolds('bulk action', WireNames::action($action), $this->allowed('bulkActions', $record));
    }

    /** @param class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertBulkActionNotAllowed(string $action, Model|int|string $record): self
    {
        return $this->assertLacks('bulk action', $this->declared($action), $this->allowed('bulkActions', $record));
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertHeaderActionVisible(UrlAction|string $action): self
    {
        return $this->assertHolds('header action', WireNames::action($action), $this->headerActions());
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertHeaderActionHidden(UrlAction|string $action): self
    {
        return $this->assertLacks('header action', $this->declared($action), $this->headerActions());
    }

    /** @return list<string> The route keys of the records, in their order. */
    public function recordKeys(): array
    {
        $name = Arr::get($this->table(), 'resource.recordRouteKeyName');

        return array_map(fn (array $record): string => is_string($name) && is_scalar($record[$name] ?? null) ? (string) $record[$name] : '', $this->records());
    }

    /** @return list<array<mixed>> */
    private function records(): array
    {
        $records = Arr::get($this->table(), 'records.data');
        Assert::assertIsArray($records, $this->told('should hold a table of records'));

        return array_values(array_filter($records, is_array(...)));
    }

    /** @return array<mixed> */
    private function record(Model|int|string $record): array
    {
        $this->assertCanSeeTableRecords($record);

        return array_combine($this->recordKeys(), $this->records())[WireNames::key($record)];
    }

    /**
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $column
     * @return array<mixed>
     */
    private function cell(Column|RelatedColumn|string $column, Model|int|string $record): array
    {
        $this->assertTableColumnExists($column);
        $cells = $this->record($record)['$cells'] ?? [];
        $cell = is_array($cells) ? $cells[WireNames::column($column)] ?? [] : [];

        return is_array($cell) ? $cell : [];
    }

    /** @return array<string, array<mixed>> */
    private function recordActions(Model|int|string $record): array
    {
        $this->assertCanSeeTableRecords($record);
        $states = Arr::get($this->table(), 'recordActions');

        /** @var array<string, array<mixed>> */
        return is_array($states) ? $states[WireNames::key($record)] ?? [] : [];
    }

    /** @return array<mixed> */
    private function recordAction(UrlAction|string $action, Model|int|string $record): array
    {
        $this->assertRecordActionVisible($action, $record);

        return $this->recordActions($record)[WireNames::action($action)];
    }

    /** @return array<mixed> */
    private function allowed(string $prop, Model|int|string $record): array
    {
        $this->assertCanSeeTableRecords($record);
        $allowed = Arr::get($this->table(), $prop);
        $names = is_array($allowed) ? $allowed[WireNames::key($record)] ?? [] : [];

        return is_array($names) ? $names : [];
    }

    /** @return list<string> Those that the user sees. A page of the panel has no header of a resource, so nothing is told of its actions. */
    private function headerActions(): array
    {
        $table = $this->table();
        $headers = array_filter(['headerActions', 'resource.table.headerActions'], fn (string $path): bool => Arr::has($table, $path));
        Assert::assertNotSame([], $headers, $this->told('has no header of a resource. For a page or a dashboard, use assertPageActionVisible() or assertPageActionHidden()'));

        return array_merge([], ...array_map($this->names(...), array_values($headers)));
    }

    /** @return list<string> The names of a list of actions, columns or filters, with those inside its groups. */
    private function names(string $path): array
    {
        $items = Arr::get($this->table(), $path);

        return is_array($items) ? array_column(self::itemsIn($items), 'name') : [];
    }

    /**
     * @param  array<mixed>  $items
     * @return list<array{name: string, item: array<mixed>}>
     */
    private static function itemsIn(array $items): array
    {
        $found = [];
        foreach ($items as $item) {
            if (! is_array($item)) {
                continue;
            }
            $name = $item['name'] ?? null;
            if (is_string($name)) {
                $found[] = ['name' => $name, 'item' => $item];
            }
            foreach (['group', 'columns'] as $nested) {
                if (is_array($item[$nested] ?? null)) {
                    $found = [...$found, ...self::itemsIn($item[$nested])];
                }
            }
        }

        return $found;
    }

    /** @param array<mixed> $names */
    private function assertHolds(string $kind, string $name, array $names): self
    {
        Assert::assertContains($name, $names, $this->told("should have the {$kind} [{$name}] and has {$this->listed($names)}"));

        return $this;
    }

    /** @param array<mixed> $names */
    private function assertLacks(string $kind, string $name, array $names): self
    {
        Assert::assertNotContains($name, $names, $this->told("should not have the {$kind} [{$name}]"));

        return $this;
    }

    /** The name of an action that the page may hide, which fails for one that no panel declares. */
    private function declared(UrlAction|string $action): string
    {
        $slug = Arr::get($this->table(), 'resource.slug');

        return DeclaredActions::named($action, is_string($slug) ? $slug : null);
    }

    private function told(string $problem): string
    {
        return "{$this->describe()} {$problem}.";
    }

    /** @param array<mixed> $names */
    private function listed(array $names): string
    {
        return $names === [] ? 'none' : implode(', ', array_filter($names, is_scalar(...)));
    }
}
