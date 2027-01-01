<?php

use Halogen\Redirects\Address;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_missing_pages', function (Blueprint $table): void {
            $table->id();
            $path = $table->string('path', Address::LONGEST)->unique();
            if (in_array(Schema::getConnection()->getDriverName(), ['mysql', 'mariadb'], true)) {
                $path->collation('utf8mb4_bin');
            }
            $table->bigInteger('hits')->default(1);
            $table->string('linked_from', Address::LONGEST)->nullable();
            $table->boolean('has_own_link')->default(false);
            $table->timestamp('first_seen_at')->useCurrent();
            $table->timestamp('last_seen_at')->useCurrent()->index();
            $table->timestamp('ignored_at')->nullable();
        });
    }
};
