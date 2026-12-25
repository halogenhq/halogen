<?php

declare(strict_types=1);

namespace Halogen\Attributes;

use Halogen\Cluster;
use Halogen\Http\PageResource;
use Halogen\Http\Pages\OfRecord;
use Halogen\PanelPage;
use Halogen\RecordPage;
use Halogen\Resource;
use ReflectionMethod;

/**
 * The attributes that do nothing, since a parent of the class answers by a method.
 *
 * @internal
 */
final class AttributeProblems
{
    /**
     * @param  array<\Halogen\Resource<*>>  $resources  With the pages.
     * @return list<string>
     */
    public static function of(array $resources): array
    {
        $members = [];
        foreach ($resources as $resource) {
            $member = $resource instanceof PageResource ? $resource->page : $resource;
            $cluster = $member->cluster();
            $members[] = $member instanceof OfRecord ? $member->declared() : $member;
            if ($cluster !== null) {
                $members[] = Cluster::of($cluster);
            }
        }
        $problems = [];
        foreach ($members as $member) {
            $slug = ClassAttributes::of($member, Slug::class);
            $navigation = ClassAttributes::of($member, Navigation::class);
            $problems[] = self::unread($member, Slug::class, ['slug' => $slug?->slug]);
            $problems[] = self::unread($member, Navigation::class, ['navigationIcon' => $navigation?->icon, ...$member instanceof RecordPage ? [] : ['navigationGroup' => $navigation?->group, 'navigationSort' => $navigation?->sort]]);
            if ($member instanceof RecordPage && ($navigation?->group !== null || $navigation?->sort !== null)) {
                $problems[] = [$member::class.' is a page of a record, which has no group and no sort: leave `#[Navigation]` its icon alone.'];
            }
        }

        return array_values(array_unique(array_merge([], ...$problems)));
    }

    /**
     * @param  \Halogen\Resource<*>|PanelPage|Cluster|RecordPage<*, *>  $member
     * @param  class-string  $attribute
     * @param  array<string, mixed>  $facts  What the attribute says, by the method that reads it.
     * @return list<string>
     */
    private static function unread(Resource|PanelPage|Cluster|RecordPage $member, string $attribute, array $facts): array
    {
        $holder = ClassAttributes::holder($member, $attribute);
        $problems = [];
        foreach ($facts as $name => $fact) {
            $method = new ReflectionMethod($member, $name);
            $parent = $method->getDeclaringClass()->getName();
            if ($holder !== null && $fact !== null && is_subclass_of($holder, $parent) && $method->invoke($member) !== $fact) {
                $problems[] = "{$holder} has `#[".class_basename($attribute)."]`, and {$parent}::{$name}() answers in its place: override {$name}() instead.";
            }
        }

        return $problems;
    }
}
