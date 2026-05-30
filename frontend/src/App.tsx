import { useEffect, useState } from 'react'

function App() {
  const [message, setMessage] = useState<string>('Loading...')

  useEffect(() => {
    // AxumのAPIへリクエストを送信
    fetch('http://localhost:5170/api/hello')
      .then((res) => res.text())
      .then((data) => setMessage(data))
      .catch(() => setMessage('Error connecting to backend'))
  }, [])

  return (
    <div style={{ padding: '2rem', fontFamily: 'sans-serif' }}>
      <h1>React × Axum</h1>
      <p>Backend status: <strong>{message}</strong></p>
    </div>
  )
}

export default App