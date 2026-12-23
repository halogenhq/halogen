<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // A path tells case and accents apart, which the default collations of MySQL and MariaDB ignore.
        $collation = in_array(Schema::getConnection()->getDriverName(), ['mysql', 'mariadb'], true) ? 'utf8mb4_bin' : null;

        Schema::create('redirects', function (Blueprint $table) use ($collation): void {
            $table->id();
            // The application's own migration adds the foreign key, since the plugin doesn't know the table of the posts.
            $table->foreignId('post_id')->nullable()->index();
            $from = $table->string('from_path', 512)->unique();
            $to = $table->string('to_path', 512)->index();
            if ($collation !== null) {
                $from->collation($collation);
                $to->collation($collation);
            }
            $table->string('status')->default('moved_permanently');
            $table->timestamps();
            $table->index('created_at');
        });
    }
};
