<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RichEditorBlockForm extends WireObject
{
    /** @param  Map<list<IconElement>>|Absent  $iconNodes */
    public function __construct(
        public Form $form,
        public string $heading,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
