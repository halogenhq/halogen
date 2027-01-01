<?php

use Halogen\Redirects\Address;
use Halogen\Redirects\RedirectStatus;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_redirects', function (Blueprint $table): void {
            $table->id();
            $table->string('owner_type')->nullable();
            $table->string('owner_id')->nullable();
            $from = $table->string('from_path', Address::LONGEST)->unique();
            $to = $table->text('to_path');
            // A path tells case and accents apart, which the default collations of MySQL and MariaDB ignore.
            if (in_array(Schema::getConnection()->getDriverName(), ['mysql', 'mariadb'], true)) {
                $from->collation('utf8mb4_bin');
                $to->collation('utf8mb4_bin');
            }
            $table->string('status')->default(RedirectStatus::Permanent->value);
            $table->bigInteger('hits')->default(0);
            $table->timestamp('last_hit_at')->nullable();
            $table->timestamps();

            // A record's old addresses, and the list's default sort.
            $table->index(['owner_type', 'owner_id']);
            $table->index('created_at');
        });
    }
};
