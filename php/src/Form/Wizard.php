<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\Wizard as Schema;

/** Asks for fields in steps. "Next" validates the step's fields on the server, and the last step saves them all. */
final class Wizard extends Layout
{
    use LocksFields, TakesPlace;

    private int $startOnStep = 1;

    /** @var list<Operation>|Absent */
    private array|Absent $skippableOn = Absent::Property;

    private string|Absent $submitLabel = Absent::Property;

    private Icon|CustomIcon|Absent $completedIcon = Absent::Property;

    /** @param list<Step> $steps */
    private function __construct(private readonly array $steps) {}

    /** @param list<Step> $steps */
    public static function make(array $steps): self
    {
        return new self($steps);
    }

    /** Lets the user open any step at once. */
    public function skippable(): self
    {
        return $this->skippableOn(Operation::Create, Operation::Edit);
    }

    /** Lets the user open any step at once on those pages, such as the edit page of a record that has each field already. */
    public function skippableOn(Operation ...$operations): self
    {
        $this->skippableOn = array_values($operations);

        return $this;
    }

    /** The step that opens first, by its position from 1. */
    public function startOnStep(int $position): self
    {
        $this->startOnStep = $position;

        return $this;
    }

    /** What the last step's button says, in place of "Create" or "Save". */
    public function submitLabel(string $label): self
    {
        $this->submitLabel = $label;

        return $this;
    }

    public function completedIcon(Icon|CustomIcon $icon): self
    {
        $this->completedIcon = $icon;

        return $this;
    }

    /** @internal */
    public function components(): array
    {
        return $this->steps;
    }

    /** @internal */
    public function misuses(): array
    {
        return Position::problems('Wizard', 'step', array_map(fn (Step $step): string => $step->resolvedKey(), $this->steps), $this->startOnStep, 'startOnStep()');
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            completedIcon: $this->completedIcon,
            skippableOn: $this->skippableOn,
            startStep: $this->startOnStep === 1 ? Absent::Property : ($this->steps[$this->startOnStep - 1] ?? null)?->resolvedKey() ?? Absent::Property,
            submitLabel: $this->submitLabel,
        );
    }
}
