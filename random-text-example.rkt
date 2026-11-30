#lang racket

(define chars
  "abcdefghijklmnopqrstuvwxyz ")

(define (random-text n)
  (if (= n 0)
      ""
      (string-append
       (string (string-ref chars (random 27)))
       (random-text (- n 1)))))

(define text
  (random-text 10000))

;; (displayln text)

(define words
  (string-split text))

(displayln words)
(displayln (map string-length words))

(displayln
 (length
  (filter (lambda (word)
           (<= (string-length word) 5))
          words)))
