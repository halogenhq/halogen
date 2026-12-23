<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use PHPUnit\Framework\Assert;

/** What a test asserts of the form of a page, whose conditions it evaluates over the values that the page starts with. */
trait AssertsForm
{
    abstract protected function form(): ReadForm;

    abstract protected function describe(): string;

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldExists(Column|RelatedColumn|string $field): self
    {
        $this->field($field);

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldDoesNotExist(Column|RelatedColumn|string $field): self
    {
        $name = WireNames::column($field);
        Assert::assertNull($this->form()->field($name), "{$this->describe()} should have no field [{$name}].");

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldHidden(Column|RelatedColumn|string $field): self
    {
        [$name] = $this->field($field);
        Assert::assertTrue($this->form()->isHidden($name), "{$this->describe()} should hide the field [{$name}].");

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldVisible(Column|RelatedColumn|string $field): self
    {
        [$name] = $this->field($field);
        Assert::assertFalse($this->form()->isHidden($name), "{$this->describe()} should show the field [{$name}].");

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldDisabled(Column|RelatedColumn|string $field): self
    {
        [$name] = $this->field($field);
        Assert::assertTrue($this->form()->isDisabled($name), "{$this->describe()} should disable the field [{$name}].");

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldEnabled(Column|RelatedColumn|string $field): self
    {
        [$name] = $this->field($field);
        Assert::assertFalse($this->form()->isDisabled($name), "{$this->describe()} should enable the field [{$name}].");

        return $this;
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $field */
    public function assertFormFieldReadOnly(Column|RelatedColumn|string $field): self
    {
        [$name, $props] = $this->field($field);
        Assert::assertTrue($props['readOnly'] ?? false, "{$this->describe()} should make the field [{$name}] read-only.");

        return $this;
    }

    /**
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $field
     * @return array{string, array<mixed>}
     */
    private function field(Column|RelatedColumn|string $field): array
    {
        $name = WireNames::column($field);
        $form = $this->form();
        $props = $form->field($name);
        Assert::assertNotNull($props, "{$this->describe()} should have the field [{$name}] and has ".(implode(', ', $form->names()) ?: 'none').'.');

        return [$name, $props];
    }
}
