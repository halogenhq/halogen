<?php

declare(strict_types=1);

use Halogen\Relations\ManagedResource;
use Halogen\Resource;

/** What a host may override on a resource and a relation manager leaves at its default, with the reason. */
const NOT_MANAGED = [
    'its order is that of its own list' => ['beforeReorder', 'afterReorder'],
    'its records open in modals over the page of the owner' => [
        'autosave', 'createHeaderActions', 'createPageRedirect', 'editHeaderActions', 'editPageRedirect', 'footerWidgets', 'hasCombinedRelationManagers', 'hasEditPage', 'hasRecordNavigation',
        'hasViewPage', 'headerWidgets', 'lenses', 'maxContentWidth', 'pageHeading', 'recordHeading', 'recordSubNavigation', 'relationManagers', 'viewHeaderActions',
    ],
    'the pages of the related resource show it' => ['hasDiscussions', 'infolist', 'isRestorable'],
    'the sidebar has no item of it' => ['hasNavigation', 'navigationActiveIcon', 'navigationGroup', 'navigationIcon', 'navigationParentItem', 'navigationSort'],
    'the search and the programs ask the related resource' => ['ai', 'api', 'globalSearch'],
    'its owner is its parent, whose resource the tenant pays for' => ['parentRelationship', 'requiresTenantSubscription'],
];

it('answers for each method of a resource that a host may override, or says why not', function () {
    $open = array_filter(
        (new ReflectionClass(Resource::class))->getMethods(ReflectionMethod::IS_PUBLIC | ReflectionMethod::IS_PROTECTED),
        fn (ReflectionMethod $method): bool => ! $method->isFinal() && ! $method->isStatic() && ! str_contains((string) $method->getDocComment(), '@internal'),
    );
    $left = array_filter(array_column($open, 'name'), fn (string $name): bool => (new ReflectionMethod(ManagedResource::class, $name))->getDeclaringClass()->getName() !== ManagedResource::class);

    expect(array_values($left))->toEqualCanonicalizing(array_merge(...array_values(NOT_MANAGED)));
});
