export interface PacketInfo {
  packet_size? : number,
  data_link?: DataLinkFrame;
  ip?: IpPacketV4;
  transport?: Datagram;
  http?: WeatherAppId
}

export interface WeatherAppId{
  app_id: string
}
export interface DataLinkFrame {
  src_mac: string;
  dst_mac: string;
  ethertype: number;
}

export interface IpPacketV4 {
  src: string;
  dst: string;
  protocol: number;
  ttl: number;
  header_len: number;
  total_len: number;
}

export interface Datagram{
    src_port: number;
    dst_port: number;
    seq: number;
    ack: number;
    flags: number;
    header_len: number;
    payload?: string | null;
  };

export interface ErrorResponse {
  code: string;
  error: string;
}

export type FilterParams = {
  src_ip? : string,
  dst_ip? : string, 
  src_port? : number,
  dst_port? : number
}

export interface ImportedCapture {
  filename: string;
  packets: PacketInfo[];
}
