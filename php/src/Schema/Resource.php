<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Resource extends WireObject
{
    protected const array TAGS = ['v' => 1];

    /**
     * @param  list<Breadcrumb>|Absent  $breadcrumbs
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public Form $form,
        public string $modelLabel,
        public string $navigationLabel,
        public string $pluralModelLabel,
        public string $recordRouteKeyName,
        public string $slug,
        public Table $table,
        public int|Absent $autosave = Absent::Property,
        public array|Absent $breadcrumbs = Absent::Property,
        public bool|Absent $formActionsAreSticky = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Infolist|Absent $infolist = Absent::Property,
        public string|Absent $lens = Absent::Property,
        public Width|Absent $maxContentWidth = Absent::Property,
        public bool|Absent $openToAi = Absent::Property,
        public string|Absent $recordTitleAttribute = Absent::Property,
        public bool|Absent $withoutRecordNavigation = Absent::Property,
    ) {}
}
