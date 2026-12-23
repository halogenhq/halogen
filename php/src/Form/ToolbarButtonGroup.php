<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\RichEditorTool;
use Halogen\Schema\ToolbarButtonGroup as Schema;

/** A dropdown of tools in a rich editor's toolbar. It shows the icon of the tool that is on where the cursor is. */
final class ToolbarButtonGroup
{
    private Icon|CustomIcon|null $icon = null;

    private bool $hasTextualButtons = false;

    /** @param list<RichEditorTool> $tools */
    private function __construct(private readonly string $label, public readonly array $tools) {}

    /** @param list<RichEditorTool> $tools */
    public static function make(string $label, array $tools): self
    {
        return new self($label, $tools);
    }

    /** Shows this icon, whatever tool is on. */
    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** Lists the tools by their labels beside their icons. */
    public function textualButtons(): self
    {
        $this->hasTextualButtons = true;

        return $this;
    }

    /**
     * @internal
     *
     * @param  list<RichEditorTool>  $removed
     */
    public function without(array $removed): ?self
    {
        $tools = array_values(array_filter($this->tools, fn (RichEditorTool $tool): bool => ! in_array($tool, $removed, true)));

        if ($tools === []) {
            return null;
        }
        $group = new self($this->label, $tools);
        [$group->icon, $group->hasTextualButtons] = [$this->icon, $this->hasTextualButtons];

        return $group;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->label, $this->tools, icon: $this->icon ?? Absent::Property, textualButtons: $this->hasTextualButtons ?: Absent::Property);
    }
}
