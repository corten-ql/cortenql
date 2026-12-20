-- Something to query. A real service would not have this migration.
INSERT INTO authors (id, name, email) VALUES
    (1, 'Ada', 'ada@example.com'),
    (2, 'Grace', 'grace@example.com'),
    (3, 'Edsger', 'edsger@example.com');

INSERT INTO posts (id, author_id, title, body) VALUES
    (1, 1, 'Notes on the engine', 'It weaves algebraic patterns.'),
    (2, 2, 'A bug in the relay', 'We taped it into the log book.'),
    (3, 3, 'On go to', 'It should be abolished from all higher level languages.'),
    (4, 1, 'The first loop', 'A cycle of operations can repeat.'),
    (5, 2, 'Nanoseconds', 'They are about a foot long.');

INSERT INTO comments (post_id, author_id, text) VALUES
    (5, 1, 'May I have one?'),
    (5, 3, 'Elegant.'),
    (4, 2, 'How often?'),
    (3, 1, 'Agreed.'),
    (1, 2, 'Where can I buy it?'),
    (1, 3, 'Prove it first.');
