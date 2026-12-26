<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FieldBase extends WireObject
{
    /**
     * @param  list<FieldSlot>|Absent  $afterLabel
     * @param  list<FieldSlot>|Absent  $belowContent
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  list<Operation>|Absent  $disabledOn
     * @param  list<Operation>|Absent  $hiddenOn
     * @param  list<FormAction>|Absent  $hintActions
     * @param  list<FormAction>|Absent  $prefixActions
     * @param  list<string>|Absent  $requiredLocales
     * @param  list<Operation>|Absent  $requiredOn
     * @param  list<FormAction>|Absent  $suffixActions
     */
    public function __construct(
        public string $label,
        public string $name,
        public bool $required,
        public array|Absent $afterLabel = Absent::Property,
        public bool|Absent $autofocus = Absent::Property,
        public array|Absent $belowContent = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public mixed $default = Absent::Property,
        public bool|Absent $dehydratedWhenHidden = Absent::Property,
        public DeriveFrom|Absent $deriveFrom = Absent::Property,
        public bool|Absent $disabled = Absent::Property,
        public array|Absent $disabledOn = Absent::Property,
        public Expr|Absent $disabledWhen = Absent::Property,
        public string|Absent $helperText = Absent::Property,
        public string|Absent $helperTextHtml = Absent::Property,
        public bool|Absent $hiddenLabel = Absent::Property,
        public array|Absent $hiddenOn = Absent::Property,
        public Expr|Absent $hiddenWhen = Absent::Property,
        public string|Absent $hint = Absent::Property,
        public array|Absent $hintActions = Absent::Property,
        public Color|CustomColor|Absent $hintColor = Absent::Property,
        public string|Absent $hintHtml = Absent::Property,
        public CustomIcon|Icon|Absent $hintIcon = Absent::Property,
        public string|Absent $hintIconTooltip = Absent::Property,
        public bool|Absent $inlineLabel = Absent::Property,
        public LiveField|Absent $live = Absent::Property,
        public bool|Absent $liveValidation = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public array|Absent $prefixActions = Absent::Property,
        public bool|Absent $readOnly = Absent::Property,
        public array|Absent $requiredLocales = Absent::Property,
        public array|Absent $requiredOn = Absent::Property,
        public Expr|Absent $requiredWhen = Absent::Property,
        public array|Absent $suffixActions = Absent::Property,
        public bool|Absent $translatable = Absent::Property,
        public bool|Absent $visibleTo = Absent::Property,
        public Expr|Absent $visibleWhen = Absent::Property,
        public bool|Absent $withoutRequiredMark = Absent::Property,
    ) {}
}
