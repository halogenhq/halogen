<?php

declare(strict_types=1);

// Writes src/Schema/Icon.php from the contract: `composer icons`.

$contract = json_decode((string) file_get_contents(__DIR__.'/../../contract/v1/icons.schema.json'), true, flags: JSON_THROW_ON_ERROR);

$cases = array_map(
    fn (string $name): string => '    case '.str_replace('-', '', ucwords($name, '-'))." = '{$name}';\n",
    $contract['$defs']['LucideIcon']['enum'],
);

file_put_contents(__DIR__.'/../src/Schema/Icon.php', <<<PHP
    <?php

    declare(strict_types=1);

    namespace Halogen\Schema;

    // Written by `composer icons` from the contract.
    enum Icon: string
    {

    PHP.implode('', $cases)."}\n");
